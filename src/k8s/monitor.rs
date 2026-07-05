use k8s_openapi::api::core::v1::Namespace;
use kube::{
    api::ListParams,
    Api, Client,
};


pub struct Monitor {
    client: Client,
}


impl Monitor {
    pub async fn new() -> anyhow::Result<Self> {
        let client = Client::try_default().await?;

        Ok(Self { client })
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
}

