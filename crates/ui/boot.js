// Starts the WebAssembly module. The security policy blocks inline scripts.
import init from "/assets/forkdeck-ui.js";

init({ module_or_path: "/assets/forkdeck-ui_bg.wasm" });
