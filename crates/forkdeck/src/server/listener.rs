//! The header read timeout of the Go server. A request head must arrive in time. The time
//! starts at the connect, or at the first byte of a later request. An idle connection stays.

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::Router;
use axum::extract::connect_info::{Connected, IntoMakeServiceWithConnectInfo};
use axum::extract::{ConnectInfo, Request};
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::serve::{IncomingStream, Listener};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, Sleep, sleep_until};

use super::lock;

pub const HEADER_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
struct Head {
    /// The next bytes belong to a request head.
    waiting: bool,
    deadline: Option<Instant>,
}

/// The head state of one connection.
#[derive(Clone)]
pub struct Conn(Arc<Mutex<Head>>);

pub struct Timed {
    inner: TcpListener,
    timeout: Duration,
}

impl Timed {
    pub fn new(inner: TcpListener, timeout: Duration) -> Timed {
        Timed { inner, timeout }
    }
}

pub struct Stream {
    io: TcpStream,
    head: Conn,
    timeout: Duration,
    sleep: Pin<Box<Sleep>>,
}

impl Listener for Timed {
    type Io = Stream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Stream, SocketAddr) {
        let (io, addr) = Listener::accept(&mut self.inner).await;
        let deadline = Instant::now() + self.timeout;
        let head = Head {
            waiting: true,
            deadline: Some(deadline),
        };
        let stream = Stream {
            io,
            head: Conn(Arc::new(Mutex::new(head))),
            timeout: self.timeout,
            sleep: Box::pin(sleep_until(deadline)),
        };
        (stream, addr)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.inner.local_addr()
    }
}

impl Connected<IncomingStream<'_, Timed>> for Conn {
    fn connect_info(stream: IncomingStream<'_, Timed>) -> Conn {
        stream.io().head.clone()
    }
}

async fn mark(ConnectInfo(conn): ConnectInfo<Conn>, req: Request, next: Next) -> Response {
    *lock(&conn.0) = Head::default();
    let response = next.run(req).await;
    lock(&conn.0).waiting = true;
    response
}

/// The service of a router behind a `Timed` listener.
pub fn service(app: Router) -> IntoMakeServiceWithConnectInfo<Router, Conn> {
    app.layer(from_fn(mark))
        .into_make_service_with_connect_info::<Conn>()
}

impl AsyncRead for Stream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        let deadline = lock(&this.head.0).deadline;
        if let Some(deadline) = deadline {
            if this.sleep.deadline() != deadline {
                this.sleep.as_mut().reset(deadline);
            }
            if this.sleep.as_mut().poll(cx).is_ready() {
                return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
            }
        }
        let before = buf.filled().len();
        let read = Pin::new(&mut this.io).poll_read(cx, buf);
        if buf.filled().len() > before {
            let mut head = lock(&this.head.0);
            if head.waiting && head.deadline.is_none() {
                head.deadline = Some(Instant::now() + this.timeout);
            }
        }
        read
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write(cx, buf)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.io.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_shutdown(cx)
    }
}
