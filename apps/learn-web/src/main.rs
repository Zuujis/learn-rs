//! Zuujis Learn in the browser. `packaging/web/package.sh` builds it into the site.

#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("learn-web only runs in a browser: build the site with packaging/web/package.sh");
}
