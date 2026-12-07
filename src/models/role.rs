use laravel::model::model;

#[model]
pub struct Role {
    pub id: u64,
    pub slug: String,
    pub name: String,
}
