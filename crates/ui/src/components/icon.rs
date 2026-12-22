//! The hand-built 24x24 icons. Each icon is stroked unless `fill` is true.

use leptos::prelude::*;

struct IconDef {
    d: &'static str,
    fill: bool,
    /// An extra filled path. Empty means none.
    solid: &'static str,
}

fn def(name: &str) -> IconDef {
    match name {
        "close" => IconDef {
            d: "M6 6l12 12M18 6L6 18",
            fill: false,
            solid: "",
        },
        "help" => IconDef {
            d: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.6 9.4a2.5 2.5 0 1 1 3.6 2.2c-.8.5-1.2 1-1.2 1.9M12 16.6v.4",
            fill: false,
            solid: "",
        },
        "theme" => IconDef {
            d: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            fill: false,
            solid: "M12 3a9 9 0 0 1 0 18z",
        },
        "legend" => IconDef {
            d: "M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01",
            fill: false,
            solid: "",
        },
        "copy" => IconDef {
            d: "M9 9h10v11H9zM15 9V4H5v11h4",
            fill: false,
            solid: "",
        },
        "more" => IconDef {
            d: "M12 5.5a1.5 1.5 0 1 0 0 .01zM12 12a1.5 1.5 0 1 0 0 .01zM12 18.5a1.5 1.5 0 1 0 0 .01z",
            fill: true,
            solid: "",
        },
        "quote" => IconDef {
            d: "M10 7H5v6h3c0 2-1 3-3 3.5M19 7h-5v6h3c0 2-1 3-3 3.5",
            fill: false,
            solid: "",
        },
        "check" => IconDef {
            d: "M5 12.5l4.5 4.5L19 7.5",
            fill: false,
            solid: "",
        },
        "expand" => IconDef {
            d: "M6 9l6 6 6-6",
            fill: false,
            solid: "",
        },
        "chevronLeft" => IconDef {
            d: "M15 6l-6 6 6 6",
            fill: false,
            solid: "",
        },
        "chevronRight" => IconDef {
            d: "M9 6l6 6-6 6",
            fill: false,
            solid: "",
        },
        "finish" => IconDef {
            d: "M6 21V4M6 5h11l-2 4 2 4H6",
            fill: false,
            solid: "",
        },
        "info" => IconDef {
            d: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v6M12 7.6v.4",
            fill: false,
            solid: "",
        },
        "skip" => IconDef {
            d: "M5 6l7 6-7 6zM14 6l7 6-7 6z",
            fill: false,
            solid: "",
        },
        "star" => IconDef {
            d: "M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9L12 16.9 6.8 19.7l1-5.9-4.3-4.1 5.9-.8z",
            fill: false,
            solid: "",
        },
        "undo" => IconDef {
            d: "M9 7L4 12l5 5M4 12h10a6 6 0 0 1 0 10h-2",
            fill: false,
            solid: "",
        },
        "warn" => IconDef {
            d: "M12 4l9 16H3zM12 10v4.5M12 17v.4",
            fill: false,
            solid: "",
        },
        "lock" => IconDef {
            d: "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3",
            fill: false,
            solid: "",
        },
        "swap" => IconDef {
            d: "M7 7h13M16 3l4 4-4 4M17 17H4M8 13l-4 4 4 4",
            fill: false,
            solid: "",
        },
        "deferIcon" => IconDef {
            d: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7.5V12l3 2",
            fill: false,
            solid: "",
        },
        "sparkle" => IconDef {
            d: "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.7 2 2 .7-2 .7-.7 2-.7-2-2-.7 2-.7z",
            fill: false,
            solid: "",
        },
        "send" => IconDef {
            d: "M4 12l16-8-6 17-3-7zM11 14l9-10",
            fill: false,
            solid: "",
        },
        "refresh" => IconDef {
            d: "M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7",
            fill: false,
            solid: "",
        },
        // "mark"
        _ => IconDef {
            d: "M4 6h10M4 12h16M4 18h7M17 4l3 2-3 2",
            fill: false,
            solid: "",
        },
    }
}

#[component]
pub fn Icon(name: &'static str, #[prop(default = 24)] size: u32) -> impl IntoView {
    let def = def(name);
    view! {
        <svg
            class="fd-icon"
            width=size
            height=size
            viewBox="0 0 24 24"
            aria-hidden="true"
            focusable="false"
            fill=if def.fill { "currentColor" } else { "none" }
            stroke=if def.fill { "none" } else { "currentColor" }
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d=def.d></path>
            {(!def.solid.is_empty())
                .then(|| view! { <path d=def.solid fill="currentColor"></path> })}
        </svg>
    }
}
