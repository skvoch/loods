mod k8s;

use k8s::monitor::Monitor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let monitor = Monitor::new().await?;

    let namespaces = monitor.get_namespaces().await?;

    println!("Namespaces:");

    for ns in namespaces {
        println!("{ns}");
    }

    Ok(())
}