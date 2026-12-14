//! A saved tape, served: `cargo r -p exec_viz --example serve -- <tape> <port>`. `EXEC_VIZ_WEB_DIR` must hold the
//! front-end.

use exec_viz::Viz;

#[tokio::main]
async fn main() {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let [path, port] = args.as_slice() else {
		panic!("usage: serve <tape> <port>, got {args:?}");
	};
	let viz = Viz::load(path).unwrap_or_else(|e| panic!("{e}"));
	let listener = Viz::bind(port.parse().unwrap_or_else(|e| panic!("port {port}: {e}"))).await;
	println!("http://{}", listener.local_addr().expect("bound above"));
	viz.serve_on(listener).await;
}
