use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::Runtime;
use tokio::sync::{mpsc, oneshot};

fn runtime() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("comet-tokio")
            .build()
            .expect("failed to initialize tokio runtime")
    })
}

pub fn spawn_tokio<F, T>(future: F) -> oneshot::Receiver<T>
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    runtime().spawn(async move {
        let result = future.await;
        let _ = tx.send(result);
    });
    rx
}

pub fn spawn_tokio_stream<F, T>(f: F) -> mpsc::UnboundedReceiver<T>
where
    F: FnOnce(mpsc::UnboundedSender<T>) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>>
        + Send
        + 'static,
    T: Send + 'static,
{
    let (tx, rx) = mpsc::unbounded_channel();
    runtime().spawn(async move {
        let fut = f(tx);
        fut.await;
    });
    rx
}
