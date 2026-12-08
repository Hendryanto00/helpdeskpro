use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::storage;

use crate::models::TicketAttachment;

pub async fn store(
    files: &[UploadedFile],
    ticket_id: u64,
    comment_id: Option<u64>,
    actor_id: u64,
    stored_paths: &mut Vec<String>,
) -> laravel::Result<()> {
    for file in files {
        let path = file
            .store(format!("tickets/{ticket_id}"))
            .disk("ticket_attachments")
            .await?;
        stored_paths.push(path.clone());
        let original_name: String = file
            .client_name()
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("lampiran")
            .chars()
            .filter(|character| !character.is_control())
            .take(180)
            .collect();
        create!(TicketAttachment {
            ticket_id,
            comment_id,
            uploaded_by: actor_id,
            original_name,
            storage_path: path,
            mime_type: file.content_type().unwrap_or("application/octet-stream"),
            size_bytes: file.size(),
        })
        .await?;
    }
    Ok(())
}

pub async fn remove_files(paths: &[String]) {
    for path in paths {
        let result = async { storage::disk("ticket_attachments")?.delete(path).await }.await;
        if let Err(error) = result {
            tracing::error!(%error, %path, "Gagal membersihkan lampiran transaksi yang dibatalkan");
        }
    }
}
