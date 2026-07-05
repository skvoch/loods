use std::collections::HashMap;
use k8s_openapi::api::core::v1::Pod;
use kube::Client;
use std::sync::Arc;
use tokio::sync::RwLock;

use kube::{
    api::ListParams,
    Api,
};
use kube::runtime::reflector::Lookup;

pub struct Watcher {
    client: Client,
    namespace: String,
    pods: Arc<RwLock<HashMap<String, Pod>>>,
}

impl Watcher {
    pub fn new(client: Client, namespace: String) -> Self {
        Self {
            client,
            namespace,
            pods: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Watcher {
    pub async fn init(&self) -> anyhow::Result<()> {
        let api:Api<Pod> =
            Api::namespaced(self.client.clone(), self.namespace.as_str());

        let list = api.list(&ListParams::default()).await?;
        let mut pods = self.pods.write().await;

        pods.clear();

        for pod in list.items {
            if let Some(name) = pod.metadata.name.clone() {
                pods.insert(name, pod);
            }
        }

        Ok(())
    }

    pub async fn get_pods(&self) -> Vec<Pod> {
        let pods = self.pods.read().await;

        pods.values().cloned().collect()
    }

    pub async fn get_pod(&self, name: &str) -> Option<Pod> {
        let pods = self.pods.read().await;

        pods.get(name).cloned()
    }
}