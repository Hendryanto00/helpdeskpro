# Entity Relationship Diagram (ERD)
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026

Diagram berikut menggambarkan relasi konseptual inti. Detail kolom berada pada DATABASE-DESIGN.md.

```mermaid
erDiagram
    USERS ||--o{ ROLE_USER : has
    ROLES ||--o{ ROLE_USER : grants
    USERS ||--o{ TICKETS : requests
    USERS o|--o{ TICKETS : assigned_to
    TICKET_CATEGORIES ||--o{ TICKETS : categorizes
    ASSETS o|--o{ TICKETS : related_to

    TICKETS ||--o{ TICKET_COMMENTS : has
    USERS ||--o{ TICKET_COMMENTS : writes
    TICKETS ||--o{ TICKET_ATTACHMENTS : contains
    USERS ||--o{ TICKET_ATTACHMENTS : uploads
    TICKETS ||--o{ TICKET_STATUS_HISTORIES : tracks
    USERS o|--o{ TICKET_STATUS_HISTORIES : changes

    ASSET_CATEGORIES ||--o{ ASSETS : classifies
    LOCATIONS o|--o{ ASSETS : contains
    LOCATIONS o|--o{ LOCATIONS : parent_of
    ASSETS ||--o{ ASSET_ASSIGNMENTS : assigned_history
    USERS ||--o{ ASSET_ASSIGNMENTS : receives
    USERS ||--o{ ASSET_ASSIGNMENTS : assigns
    ASSETS ||--o{ ASSET_HISTORIES : records
    USERS o|--o{ ASSET_HISTORIES : changes

    USERS ||--o{ NOTIFICATIONS : receives
    USERS o|--o{ ACTIVITY_LOGS : performs

    ROLES {
        bigint id PK
        varchar slug UK
        varchar name
    }
    ROLE_USER {
        bigint role_id FK
        bigint user_id FK
    }
    USERS {
        bigint id PK
        varchar name
        varchar email UK
        varchar password
        boolean is_active
    }
    TICKET_CATEGORIES {
        bigint id PK
        varchar name UK
        boolean is_active
    }
    TICKETS {
        bigint id PK
        varchar ticket_number UK
        bigint requester_id FK
        bigint assignee_id FK
        bigint category_id FK
        bigint asset_id FK
        varchar subject
        text description
        varchar priority
        varchar status
    }
    TICKET_COMMENTS {
        bigint id PK
        bigint ticket_id FK
        bigint user_id FK
        text body
        varchar visibility
    }
    TICKET_ATTACHMENTS {
        bigint id PK
        bigint ticket_id FK
        bigint uploaded_by FK
        varchar storage_path
    }
    TICKET_STATUS_HISTORIES {
        bigint id PK
        bigint ticket_id FK
        bigint changed_by FK
        varchar old_status
        varchar new_status
    }
    ASSET_CATEGORIES {
        bigint id PK
        varchar name UK
    }
    LOCATIONS {
        bigint id PK
        bigint parent_id FK
        varchar name
    }
    ASSETS {
        bigint id PK
        varchar asset_code UK
        bigint asset_category_id FK
        bigint location_id FK
        varchar name
        varchar serial_number
        varchar condition
        varchar status
    }
    ASSET_ASSIGNMENTS {
        bigint id PK
        bigint asset_id FK
        bigint user_id FK
        bigint assigned_by FK
        datetime assigned_at
        datetime returned_at
    }
    ASSET_HISTORIES {
        bigint id PK
        bigint asset_id FK
        bigint changed_by FK
        varchar event_type
        json old_value
        json new_value
    }
    NOTIFICATIONS {
        bigint id PK
        bigint user_id FK
        varchar type
        datetime read_at
    }
    ACTIVITY_LOGS {
        bigint id PK
        bigint user_id FK
        varchar action
        varchar subject_type
        bigint subject_id
    }
```

## Catatan
- `o|` menunjukkan relasi opsional pada sisi yang bersangkutan.
- Role menggunakan pivot `role_user` dengan unique gabungan `(role_id, user_id)`. Izin tindakan diperiksa melalui policy aplikasi.
- `ticket_attachments` dapat dikaitkan langsung ke tiket; `comment_id` opsional bila lampiran melekat pada komentar tertentu.
- Kardinalitas assignment aktif perlu dijaga oleh aturan bisnis dan transaksi.
