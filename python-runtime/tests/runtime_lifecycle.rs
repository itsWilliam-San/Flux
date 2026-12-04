use serde_json::Map;
use std::path::PathBuf;
use tokio::runtime::Builder;

use python_runtimer::{
    rpc::{RpcId, RpcRequest},
    PythonRuntime,
};

fn start_tokio() {
    let handle = thread::spawn(|| {
        let rt = Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("failed to build tokio current_thread runtime");

        rt.block_on(async {
            //
        });
    });
}

fn basic_runtime() -> PythonRuntime {
    let scripts_dir = PathBuf::from("Python Scripts/");
    let python_folder = PathBuf::from("python");

    let runtime = PythonRuntime::new(python_folder, scripts_dir).unwrap();
}

#[tokio::test]
async fn runtime_cycle() {
    let runtime = basic_runtime();

    runtime.load_all_plugins().await;
    runtime.kill_all_plugins().await;
}
