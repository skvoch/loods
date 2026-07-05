use std::collections::HashMap;
use crate::k8s::watcher::Watcher;
use k8s_openapi::api::core::v1::{Namespace, Pod};
use kube::{
    api::ListParams,
    Api, Client,
};


pub struct Monitor {
    client: Client,
    watchers: HashMap<String, Watcher>,
}

impl Monitor {
    pub async fn new() -> anyhow::Result<Self> {
        let client = Client::try_default().await?;

        Ok(Self { client, watchers: HashMap::new() })
    }

    pub async fn get_namespaces(&self) -> anyhow::Result<Vec<String>> {
        let api: Api<Namespace> = Api::all(self.client.clone());

        let list = api.list(&ListParams::default()).await?;

        let namespaces = list.
            items.
            into_iter().
            filter_map(|ns|ns.metadata.name).
            collect();


        Ok(namespaces)
    }

    pub async fn watch(&mut self, namespace :&String)  -> anyhow::Result<()>{
        let watcher = Watcher::new(
            self.client.clone(),
            namespace.clone(),
        );

        watcher.init().await?;

        self.watchers.insert(namespace.clone(), watcher);

        Ok(())
    }

    pub async fn get_pods(&self, namespace: &String) -> anyhow::Result<Vec<Pod>> {
        let watcher = self
            .watchers
            .get(namespace)
            .ok_or_else(|| anyhow::anyhow!("Watcher for namespace '{}' not found", namespace))?;

        Ok(watcher.get_pods().await)
    }
}

