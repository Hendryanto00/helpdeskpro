use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    filesystems.add_disk(
        "ticket_attachments",
        LocalDisk::new("storage/app/private/ticket_attachments"),
    );
    filesystems
}
