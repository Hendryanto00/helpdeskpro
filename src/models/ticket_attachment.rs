use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

#[model]
pub struct TicketAttachment {
    pub id: u64,
    pub ticket_id: u64,
    pub comment_id: Option<u64>,
    pub uploaded_by: u64,
    pub original_name: String,
    pub storage_path: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct AttachmentSummary {
    pub id: u64,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: u64,
}

impl From<TicketAttachment> for AttachmentSummary {
    fn from(attachment: TicketAttachment) -> Self {
        Self {
            id: attachment.id,
            original_name: attachment.original_name,
            mime_type: attachment.mime_type,
            size_bytes: attachment.size_bytes,
        }
    }
}
