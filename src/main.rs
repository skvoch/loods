mod k8s;

use kube::ResourceExt;
use kube::runtime::reflector::Lookup;
use k8s::monitor::Monitor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut monitor = Monitor::new().await?;

    let namespaces = monitor.get_namespaces().await?;

    println!("Namespaces:");

    for ns in &namespaces {
        println!("{ns}");
    }

    let namespace = namespaces[5].to_string();

    monitor.watch(&namespace).await?;
    let pods = monitor.get_pods(&namespace).await?;

    println!("Pods:");

    for pd in &pods {
        println!("{}", pd.name_any());
    }
    Ok(())
}