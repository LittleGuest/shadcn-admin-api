mod m20261214_000001_init;
mod m20261225_000001_menu_hide_sidebar;
mod m20261230_000001_menu_vben_preview;

use sea_orm_migration::prelude::*;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261214_000001_init::Migration),
            Box::new(m20261225_000001_menu_hide_sidebar::Migration),
            Box::new(m20261230_000001_menu_vben_preview::Migration),
        ]
    }
}