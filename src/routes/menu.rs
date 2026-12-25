use std::collections::HashSet;

use axum::{Json, extract::State};
use sa_token_plugin_axum::LoginIdExtractor;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde::Serialize;

use crate::AppState;
use crate::auth::load_account;
use crate::entities::{menu, role_menu};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MenuMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    active_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    badge: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    badge_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    badge_variants: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    affix_tab: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hide_in_menu: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hide_children_in_menu: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hide_sidebar: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hide_in_tab: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hide_in_breadcrumb: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ignore_access: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_num_of_open_tab: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iframe_src: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    menu_visible_with_forbidden: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuNode {
    name: String,
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    component: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    meta: Option<MenuMeta>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    children: Vec<MenuNode>,
}

pub async fn menu_tree(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<Vec<MenuNode>> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    if roles.is_empty() {
        return Err(AppError::Forbidden(
            "The account has no role assigned".into(),
        ));
    }
    let role_ids = role_ids_for(&state, &roles).await?;
    let links = role_menu::Entity::find()
        .filter(role_menu::Column::RoleId.is_in(role_ids))
        .all(&state.db)
        .await?;
    let allowed: HashSet<i64> = links.into_iter().map(|link| link.menu_id).collect();

    let menus = menu::Entity::find()
        .filter(menu::Column::Status.eq("active"))
        .order_by_asc(menu::Column::Sort)
        .order_by_asc(menu::Column::Id)
        .all(&state.db)
        .await?;

    let tree = build_tree(&menus, None, &allowed, &roles);
    Ok(Json(crate::error::ApiResponse::ok(tree)))
}

async fn role_ids_for(state: &AppState, roles: &[String]) -> Result<Vec<i64>, AppError> {
    let all = crate::entities::role::Entity::find().all(&state.db).await?;
    let ids = all
        .into_iter()
        .filter(|role| roles.iter().any(|code| code == &role.code))
        .map(|role| role.id)
        .collect();
    Ok(ids)
}

fn build_tree(
    menus: &[menu::Model],
    parent: Option<i64>,
    allowed: &HashSet<i64>,
    user_roles: &[String],
) -> Vec<MenuNode> {
    let mut nodes = Vec::new();
    for item in menus.iter().filter(|item| item.parent_id == parent) {
        if !allowed.contains(&item.id) {
            continue;
        }
        let children = build_tree(menus, Some(item.id), allowed, user_roles);
        if item.component.is_some() || !children.is_empty() {
            let visible_with_forbidden = item.menu_visible_with_forbidden
                && forbidden_roles(item)
                    .iter()
                    .any(|role| user_roles.iter().any(|granted| granted == role));
            nodes.push(MenuNode {
                name: item.name.clone(),
                path: item.path.clone(),
                component: item.component.clone(),
                redirect: item.redirect.clone(),
                meta: Some(MenuMeta {
                    title: Some(item.title.clone()),
                    icon: item.icon.clone(),
                    active_icon: item.active_icon.clone(),
                    order: Some(item.sort),
                    badge: item.badge.clone(),
                    badge_type: item.badge_type.clone(),
                    badge_variants: item.badge_variants.clone(),
                    affix_tab: truthy(item.affix_tab),
                    hide_in_menu: truthy(item.hide_in_menu),
                    hide_children_in_menu: truthy(item.hide_children_in_menu),
                    hide_sidebar: truthy(item.hide_sidebar),
                    hide_in_tab: truthy(item.hide_in_tab),
                    hide_in_breadcrumb: truthy(item.hide_in_breadcrumb),
                    ignore_access: truthy(item.ignore_access),
                    max_num_of_open_tab: item.max_num_of_open_tab,
                    iframe_src: item.iframe_src.clone(),
                    menu_visible_with_forbidden: visible_with_forbidden.then_some(true),
                }),
                children,
            });
        }
    }
    nodes
}

fn forbidden_roles(item: &menu::Model) -> Vec<String> {
    if !item.menu_visible_with_forbidden {
        return Vec::new();
    }
    serde_json::from_value(item.forbidden_roles.clone()).unwrap_or_default()
}

fn truthy(value: bool) -> Option<bool> {
    value.then_some(true)
}
