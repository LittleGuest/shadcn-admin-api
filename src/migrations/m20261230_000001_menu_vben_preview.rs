use sea_orm::ConnectionTrait;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const MENU_IDS: [i64; 4] = [43, 44, 45, 46];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        let menus = [
            (
                43,
                "VbenAntdvNext",
                "/vben-admin/antdv-next",
                "nav.items.vbenAntdvNext",
                "custom:antdv-next",
                "https://antdv-next.vben.pro",
            ),
            (
                44,
                "VbenNaive",
                "/vben-admin/naive",
                "nav.items.vbenNaive",
                "custom:naive",
                "https://naive.vben.pro",
            ),
            (
                45,
                "VbenTDesign",
                "/vben-admin/tdesign",
                "nav.items.vbenTdesign",
                "custom:tdesign",
                "https://tdesign.vben.pro",
            ),
            (
                46,
                "VbenElementPlus",
                "/vben-admin/ele",
                "nav.items.vbenElementPlus",
                "custom:element-plus",
                "https://ele.vben.pro",
            ),
        ];

        for (id, name, path, title, icon, iframe_src) in menus {
            db.execute_unprepared(&format!(
                "INSERT OR IGNORE INTO menus \
                 (id, parent_id, name, path, component, title, icon, sort, badge_type, iframe_src, forbidden_roles, status) \
                 VALUES ({id}, 39, '{name}', '{path}', 'IFrameView', '{title}', '{icon}', 0, 'dot', '{iframe_src}', '[]', 'active')"
            ))
            .await?;

            db.execute_unprepared(&format!(
                "INSERT OR IGNORE INTO role_menus (role_id, menu_id) \
                 SELECT id, {id} FROM roles WHERE code = 'super'"
            ))
            .await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        let ids = MENU_IDS
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        db.execute_unprepared(&format!("DELETE FROM role_menus WHERE menu_id IN ({ids})"))
            .await?;
        db.execute_unprepared(&format!("DELETE FROM menus WHERE id IN ({ids})"))
            .await?;

        Ok(())
    }
}
