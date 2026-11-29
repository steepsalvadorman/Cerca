use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ClientAddress {
    pub id: Uuid,
    pub client_id: Uuid,
    pub label: String,
    pub detail: String,
    /// Slug from `shared::catalog::DISTRICTS`. `None` for addresses
    /// saved before districts existed.
    pub district: Option<String>,
}

impl ClientAddress {
    pub fn new(client_id: Uuid, label: String, detail: String, district: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            client_id,
            label,
            detail,
            district,
        }
    }
}
