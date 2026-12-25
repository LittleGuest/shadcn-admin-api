use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "menus")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub parent_id: Option<i64>,
    #[sea_orm(unique)]
    pub name: String,
    pub path: String,
    pub component: Option<String>,
    pub redirect: Option<String>,
    pub title: String,
    pub icon: Option<String>,
    pub active_icon: Option<String>,
    pub sort: i64,
    pub badge: Option<String>,
    pub badge_type: Option<String>,
    pub badge_variants: Option<String>,
    pub affix_tab: bool,
    pub hide_in_menu: bool,
    pub hide_children_in_menu: bool,
    pub hide_sidebar: bool,
    pub hide_in_tab: bool,
    pub hide_in_breadcrumb: bool,
    pub ignore_access: bool,
    pub max_num_of_open_tab: Option<i64>,
    pub iframe_src: Option<String>,
    pub menu_visible_with_forbidden: bool,
    pub forbidden_roles: Json,
    pub status: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
