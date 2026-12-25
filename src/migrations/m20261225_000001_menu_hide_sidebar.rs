use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Menus::Table)
                    .add_column(
                        ColumnDef::new(Menus::HideSidebar)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Menus::Table)
                    .drop_column(Menus::HideSidebar)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Menus {
    Table,
    HideSidebar,
}