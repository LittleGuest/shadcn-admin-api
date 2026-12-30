use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use sea_orm::{
    DatabaseConnection, DbErr, EntityTrait, PaginatorTrait, Set,
};
use serde::Deserialize;
use serde_json::json;

use crate::entities::{
    app, chat, menu, message, metric, notification, role, role_menu, task, user, user_role,
    user_setting, workspace_project, workspace_todo, workspace_trend,
};
use crate::password::hash_password;

const DEMO_PASSWORD: &str = "12345678";

pub async fn run(db: &DatabaseConnection) -> Result<(), DbErr> {
    if user::Entity::find().count(db).await? > 0 {
        return Ok(());
    }

    seed_roles(db).await?;
    seed_users(db).await?;
    seed_menus(db).await?;
    seed_tasks(db).await?;
    seed_apps(db).await?;
    seed_chats(db).await?;
    seed_notifications(db).await?;
    seed_workspace(db).await?;
    seed_metrics(db).await?;
    seed_settings(db).await?;
    Ok(())
}

async fn seed_roles(db: &DatabaseConnection) -> Result<(), DbErr> {
    let roles = vec![
        role::ActiveModel {
            id: Set(1),
            code: Set("super".into()),
            name: Set("Super Admin".into()),
            description: Set(Some("Full access to every menu and endpoint".into())),
        },
        role::ActiveModel {
            id: Set(2),
            code: Set("admin".into()),
            name: Set("Admin".into()),
            description: Set(Some("Manages users and daily operations".into())),
        },
        role::ActiveModel {
            id: Set(3),
            code: Set("user".into()),
            name: Set("User".into()),
            description: Set(Some("Regular signed-in account".into())),
        },
    ];
    role::Entity::insert_many(roles).exec(db).await?;
    Ok(())
}

async fn seed_users(db: &DatabaseConnection) -> Result<(), DbErr> {
    let now = Utc::now();
    let hash = hash_password(DEMO_PASSWORD).map_err(|error| {
        DbErr::Custom(format!("failed to hash the demo password: {error}"))
    })?;

    let mut models = vec![
        user::ActiveModel {
            id: Set("u-super".into()),
            account_no: Set("ACC0001".into()),
            username: Set("super".into()),
            first_name: Set("Vben".into()),
            last_name: Set("Super".into()),
            email: Set("super@example.com".into()),
            phone_number: Set("+86 13800000001".into()),
            avatar: Set(Some("/avatars/01.png".into())),
            password_hash: Set(hash.clone()),
            status: Set("active".into()),
            role: Set("superadmin".into()),
            real_name: Set("Vben Super".into()),
            introduction: Set(Some(
                "I own a computer, and I enjoy building things.".into(),
            )),
            created_at: Set(now - Duration::days(120)),
            updated_at: Set(now - Duration::hours(2)),
        },
        user::ActiveModel {
            id: Set("u-admin".into()),
            account_no: Set("ACC0002".into()),
            username: Set("admin".into()),
            first_name: Set("Ann".into()),
            last_name: Set("Admin".into()),
            email: Set("admin@example.com".into()),
            phone_number: Set("+86 13800000002".into()),
            avatar: Set(Some("/avatars/02.png".into())),
            password_hash: Set(hash.clone()),
            status: Set("active".into()),
            role: Set("admin".into()),
            real_name: Set("Ann Admin".into()),
            introduction: Set(Some("Keeping the platform in shape.".into())),
            created_at: Set(now - Duration::days(90)),
            updated_at: Set(now - Duration::hours(5)),
        },
        user::ActiveModel {
            id: Set("u-user".into()),
            account_no: Set("ACC0003".into()),
            username: Set("user".into()),
            first_name: Set("Tom".into()),
            last_name: Set("User".into()),
            email: Set("user@example.com".into()),
            phone_number: Set("+86 13800000003".into()),
            avatar: Set(Some("/avatars/03.png".into())),
            password_hash: Set(hash.clone()),
            status: Set("active".into()),
            role: Set("manager".into()),
            real_name: Set("Tom User".into()),
            introduction: Set(Some("Here to get things done.".into())),
            created_at: Set(now - Duration::days(60)),
            updated_at: Set(now - Duration::hours(8)),
        },
    ];

    let first_names = [
        "Alex", "Jordan", "Taylor", "Morgan", "Casey", "Riley", "Jamie", "Avery", "Parker",
        "Quinn", "Rowan", "Sasha", "Drew", "Emery", "Finley", "Harper", "Kai", "Logan", "Noah",
        "Skyler",
    ];
    let last_names = [
        "Chen", "Wang", "Li", "Zhao", "Liu", "Yang", "Huang", "Wu", "Zhou", "Xu", "Sun", "Ma",
        "Zhu", "Hu", "Guo", "He", "Gao", "Lin", "Luo", "Zheng",
    ];
    let business_roles = ["superadmin", "admin", "cashier", "manager"];
    let statuses = ["active", "inactive", "invited", "suspended"];
    let mut random = Lcg::new(20_261_214);

    for index in 0..497 {
        let first = first_names[random.usize(first_names.len())];
        let last = last_names[random.usize(last_names.len())];
        let number = index + 4;
        models.push(user::ActiveModel {
            id: Set(format!("u-{number:04}")),
            account_no: Set(format!("ACC{number:04}")),
            username: Set(format!(
                "{}.{}.{number}",
                first.to_lowercase(),
                last.to_lowercase()
            )),
            first_name: Set(first.into()),
            last_name: Set(last.into()),
            email: Set(format!(
                "{}.{}.{number}@example.com",
                first.to_lowercase(),
                last.to_lowercase()
            )),
            phone_number: Set(format!(
                "+86 139{:04}{:04}",
                random.range(0, 9999),
                random.range(0, 9999)
            )),
            avatar: Set(Some(format!("/avatars/{:02}.png", (index % 6) + 1))),
            password_hash: Set(hash.clone()),
            status: Set(statuses[random.usize(statuses.len())].into()),
            role: Set(business_roles[random.usize(business_roles.len())].into()),
            real_name: Set(format!("{first} {last}")),
            introduction: Set(Some("Demo account seeded by shadcn-admin-api.".into())),
            created_at: Set(now - Duration::days(random.range(1, 365))),
            updated_at: Set(now - Duration::hours(random.range(1, 240))),
        });
    }

    for chunk in models.chunks(100) {
        user::Entity::insert_many(chunk.to_vec()).exec(db).await?;
    }

    let mut links = vec![
        user_role::ActiveModel {
            user_id: Set("u-super".into()),
            role_id: Set(1),
        },
        user_role::ActiveModel {
            user_id: Set("u-admin".into()),
            role_id: Set(2),
        },
        user_role::ActiveModel {
            user_id: Set("u-user".into()),
            role_id: Set(3),
        },
    ];
    for index in 4..=500 {
        links.push(user_role::ActiveModel {
            user_id: Set(format!("u-{index:04}")),
            role_id: Set(3),
        });
    }
    user_role::Entity::insert_many(links).exec(db).await?;
    Ok(())
}

struct MenuSeed {
    id: i64,
    parent: Option<i64>,
    name: &'static str,
    path: &'static str,
    component: Option<&'static str>,
    title: &'static str,
    icon: Option<&'static str>,
    active_icon: Option<&'static str>,
    sort: i64,
    badge: Option<&'static str>,
    badge_type: Option<&'static str>,
    hide_in_menu: bool,
    hide_children_in_menu: bool,
    hide_sidebar: bool,
    hide_in_tab: bool,
    hide_in_breadcrumb: bool,
    affix_tab: bool,
    max_num_of_open_tab: Option<i64>,
    iframe_src: Option<&'static str>,
    menu_visible_with_forbidden: bool,
    forbidden_roles: &'static [&'static str],
    roles: &'static [&'static str],
}

async fn seed_menus(db: &DatabaseConnection) -> Result<(), DbErr> {
    const ALL: &[&str] = &["super", "admin", "user"];
    const SUPER: &[&str] = &["super"];
    const ADMINS: &[&str] = &["super", "admin"];
    const NOBODY: &[&str] = &[];

    let items = vec![
        MenuSeed {
            id: 1,
            parent: None,
            name: "General",
            path: "/general",
            component: Some("BasicLayout"),
            title: "nav.groups.general",
            icon: None,
            active_icon: None,
            sort: 1,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 2,
            parent: Some(1),
            name: "Dashboard",
            path: "/",
            component: Some("/dashboard/index"),
            title: "nav.items.dashboard",
            icon: Some("lucide:layout-dashboard"),
            active_icon: None,
            sort: -1,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 3,
            parent: Some(1),
            name: "Analytics",
            path: "/analytics",
            component: Some("/dashboard/analytics/index"),
            title: "nav.items.analytics",
            icon: Some("lucide:area-chart"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: true,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 4,
            parent: Some(1),
            name: "Workspace",
            path: "/workspace",
            component: Some("/dashboard/workspace/index"),
            title: "nav.items.workspace",
            icon: Some("lucide:layout-grid"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 5,
            parent: Some(1),
            name: "Tasks",
            path: "/tasks",
            component: Some("/tasks/index"),
            title: "nav.items.tasks",
            icon: Some("lucide:list-todo"),
            active_icon: Some("lucide:list-checks"),
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 6,
            parent: Some(1),
            name: "Apps",
            path: "/apps",
            component: Some("/apps/index"),
            title: "nav.items.apps",
            icon: Some("lucide:package"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 7,
            parent: Some(1),
            name: "Chats",
            path: "/chats",
            component: Some("/chats/index"),
            title: "nav.items.chats",
            icon: Some("lucide:messages-square"),
            active_icon: None,
            sort: 0,
            badge: Some("3"),
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 42,
            parent: Some(1),
            name: "Users",
            path: "/users",
            component: Some("/users/index"),
            title: "nav.items.users",
            icon: Some("lucide:users"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ADMINS,
        },
        MenuSeed {
            id: 8,
            parent: Some(1),
            name: "Clerk",
            path: "/clerk",
            component: Some("BasicLayout"),
            title: "nav.items.securedByClerk",
            icon: Some("custom:clerk"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: true,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 9,
            parent: Some(8),
            name: "ClerkSignIn",
            path: "/clerk/sign-in",
            component: Some("/clerk/sign-in"),
            title: "nav.items.signIn",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 10,
            parent: Some(8),
            name: "ClerkSignUp",
            path: "/clerk/sign-up",
            component: Some("/clerk/sign-up"),
            title: "nav.items.signUp",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 11,
            parent: Some(8),
            name: "ClerkUserManagement",
            path: "/clerk/user-management",
            component: Some("/clerk/user-management"),
            title: "nav.items.userManagement",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 12,
            parent: None,
            name: "Pages",
            path: "/pages",
            component: Some("BasicLayout"),
            title: "nav.groups.pages",
            icon: None,
            active_icon: None,
            sort: 2,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 13,
            parent: Some(12),
            name: "Auth",
            path: "/auth",
            component: Some("BasicLayout"),
            title: "nav.items.auth",
            icon: Some("lucide:shield-check"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 14,
            parent: Some(13),
            name: "SignIn",
            path: "/sign-in",
            component: Some("/auth/sign-in"),
            title: "nav.items.signIn",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 15,
            parent: Some(13),
            name: "SignIn2",
            path: "/sign-in-2",
            component: Some("/auth/sign-in-2"),
            title: "nav.items.signIn2Col",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 16,
            parent: Some(13),
            name: "SignUp",
            path: "/sign-up",
            component: Some("/auth/sign-up"),
            title: "nav.items.signUp",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 17,
            parent: Some(13),
            name: "ForgotPassword",
            path: "/forgot-password",
            component: Some("/auth/forgot-password"),
            title: "nav.items.forgotPassword",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 18,
            parent: Some(13),
            name: "Otp",
            path: "/otp",
            component: Some("/auth/otp"),
            title: "nav.items.otp",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 19,
            parent: Some(13),
            name: "CodeLogin",
            path: "/code-login",
            component: Some("/auth/code-login"),
            title: "nav.items.codeLogin",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 20,
            parent: Some(13),
            name: "QrCodeLogin",
            path: "/qrcode-login",
            component: Some("/auth/qrcode-login"),
            title: "nav.items.qrcodeLogin",
            icon: None,
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 21,
            parent: Some(12),
            name: "Errors",
            path: "/errors",
            component: Some("BasicLayout"),
            title: "nav.items.errors",
            icon: Some("lucide:bug"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 22,
            parent: Some(21),
            name: "Unauthorized",
            path: "/errors/unauthorized",
            component: Some("/errors/401"),
            title: "nav.items.unauthorized",
            icon: Some("lucide:lock"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 23,
            parent: Some(21),
            name: "Forbidden",
            path: "/errors/forbidden",
            component: Some("/errors/403"),
            title: "nav.items.forbidden",
            icon: Some("lucide:user-x"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 24,
            parent: Some(21),
            name: "NotFound",
            path: "/errors/not-found",
            component: Some("/errors/404"),
            title: "nav.items.notFound",
            icon: Some("lucide:file-x"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 25,
            parent: Some(21),
            name: "InternalServerError",
            path: "/errors/internal-server-error",
            component: Some("/errors/500"),
            title: "nav.items.internalServerError",
            icon: Some("lucide:server-off"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 26,
            parent: Some(21),
            name: "MaintenanceError",
            path: "/errors/maintenance-error",
            component: Some("/errors/503"),
            title: "nav.items.maintenanceError",
            icon: Some("lucide:construction"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 27,
            parent: None,
            name: "Other",
            path: "/other",
            component: Some("BasicLayout"),
            title: "nav.groups.other",
            icon: None,
            active_icon: None,
            sort: 3,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 28,
            parent: Some(27),
            name: "AccessDemo",
            path: "/demos/access",
            component: Some("/demos/access/index"),
            title: "nav.items.accessDemo",
            icon: Some("lucide:shield-check"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: Some(3),
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 29,
            parent: Some(27),
            name: "Profile",
            path: "/profile",
            component: Some("/_core/profile/index"),
            title: "nav.items.profile",
            icon: Some("lucide:user-cog"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: true,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: true,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 30,
            parent: Some(27),
            name: "Settings",
            path: "/settings",
            component: Some("BasicLayout"),
            title: "nav.items.settings",
            icon: Some("lucide:settings"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: true,
            forbidden_roles: &["admin"],
            roles: ADMINS,
        },
        MenuSeed {
            id: 31,
            parent: Some(30),
            name: "SettingsProfile",
            path: "/settings",
            component: Some("/_core/settings/index"),
            title: "nav.items.profile",
            icon: Some("lucide:user-cog"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 32,
            parent: Some(30),
            name: "SettingsAccount",
            path: "/settings/account",
            component: Some("/_core/settings/account"),
            title: "nav.items.account",
            icon: Some("lucide:wrench"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 33,
            parent: Some(30),
            name: "SettingsAppearance",
            path: "/settings/appearance",
            component: Some("/_core/settings/appearance"),
            title: "nav.items.appearance",
            icon: Some("lucide:palette"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 34,
            parent: Some(30),
            name: "SettingsNotifications",
            path: "/settings/notifications",
            component: Some("/_core/settings/notifications"),
            title: "nav.items.notifications",
            icon: Some("lucide:bell"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 35,
            parent: Some(30),
            name: "SettingsDisplay",
            path: "/settings/display",
            component: Some("/_core/settings/display"),
            title: "nav.items.display",
            icon: Some("lucide:monitor"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: true,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 36,
            parent: Some(27),
            name: "About",
            path: "/about",
            component: Some("/_core/about/index"),
            title: "nav.items.about",
            icon: Some("lucide:copyright"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: true,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: ALL,
        },
        MenuSeed {
            id: 37,
            parent: None,
            name: "Demos",
            path: "/demos",
            component: Some("BasicLayout"),
            title: "nav.groups.demos",
            icon: None,
            active_icon: None,
            sort: 4,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 38,
            parent: Some(37),
            name: "AntDesign",
            path: "/demos/ant-design",
            component: Some("/demos/antd/index"),
            title: "nav.items.antDesign",
            icon: Some("lucide:blocks"),
            active_icon: None,
            sort: 1,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 39,
            parent: Some(37),
            name: "VbenProject",
            path: "/vben-project",
            component: Some("BasicLayout"),
            title: "nav.items.vbenProject",
            icon: Some("lucide:folder-git-2"),
            active_icon: None,
            sort: -1,
            badge: None,
            badge_type: Some("dot"),
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 40,
            parent: Some(39),
            name: "VbenDocument",
            path: "/vben-admin/document",
            component: Some("IFrameView"),
            title: "nav.items.vbenDocument",
            icon: Some("lucide:book-open-text"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: Some("https://doc.vben.pro"),
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 41,
            parent: Some(39),
            name: "VbenGithub",
            path: "https://github.com/vbenjs/vue-vben-admin",
            component: Some("IFrameView"),
            title: "nav.items.vbenGithub",
            icon: Some("custom:github"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: None,
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: None,
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 43,
            parent: Some(39),
            name: "VbenAntdvNext",
            path: "/vben-admin/antdv-next",
            component: Some("IFrameView"),
            title: "nav.items.vbenAntdvNext",
            icon: Some("custom:antdv-next"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: Some("dot"),
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: Some("https://antdv-next.vben.pro"),
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 44,
            parent: Some(39),
            name: "VbenNaive",
            path: "/vben-admin/naive",
            component: Some("IFrameView"),
            title: "nav.items.vbenNaive",
            icon: Some("custom:naive"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: Some("dot"),
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: Some("https://naive.vben.pro"),
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 45,
            parent: Some(39),
            name: "VbenTDesign",
            path: "/vben-admin/tdesign",
            component: Some("IFrameView"),
            title: "nav.items.vbenTdesign",
            icon: Some("custom:tdesign"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: Some("dot"),
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: Some("https://tdesign.vben.pro"),
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
        MenuSeed {
            id: 46,
            parent: Some(39),
            name: "VbenElementPlus",
            path: "/vben-admin/ele",
            component: Some("IFrameView"),
            title: "nav.items.vbenElementPlus",
            icon: Some("custom:element-plus"),
            active_icon: None,
            sort: 0,
            badge: None,
            badge_type: Some("dot"),
            hide_in_menu: false,
            hide_children_in_menu: false,
            hide_sidebar: false,
            hide_in_tab: false,
            hide_in_breadcrumb: false,
            affix_tab: false,
            max_num_of_open_tab: None,
            iframe_src: Some("https://ele.vben.pro"),
            menu_visible_with_forbidden: false,
            forbidden_roles: NOBODY,
            roles: SUPER,
        },
    ];

    let mut menu_models = Vec::new();
    let mut role_links = Vec::new();
    for item in items {
        menu_models.push(menu::ActiveModel {
            id: Set(item.id),
            parent_id: Set(item.parent),
            name: Set(item.name.into()),
            path: Set(item.path.into()),
            component: Set(item.component.map(Into::into)),
            redirect: Set(None),
            title: Set(item.title.into()),
            icon: Set(item.icon.map(Into::into)),
            active_icon: Set(item.active_icon.map(Into::into)),
            sort: Set(item.sort),
            badge: Set(item.badge.map(Into::into)),
            badge_type: Set(item.badge_type.map(Into::into)),
            badge_variants: Set(None),
            affix_tab: Set(item.affix_tab),
            hide_in_menu: Set(item.hide_in_menu),
            hide_children_in_menu: Set(item.hide_children_in_menu),
            hide_sidebar: Set(item.hide_sidebar),
            hide_in_tab: Set(item.hide_in_tab),
            hide_in_breadcrumb: Set(item.hide_in_breadcrumb),
            ignore_access: Set(false),
            max_num_of_open_tab: Set(item.max_num_of_open_tab),
            iframe_src: Set(item.iframe_src.map(Into::into)),
            menu_visible_with_forbidden: Set(item.menu_visible_with_forbidden),
            forbidden_roles: Set(json!(item.forbidden_roles)),
            status: Set("active".into()),
        });
        for code in item.roles {
            let role_id = match *code {
                "super" => 1,
                "admin" => 2,
                _ => 3,
            };
            role_links.push(role_menu::ActiveModel {
                role_id: Set(role_id),
                menu_id: Set(item.id),
            });
        }
    }
    menu::Entity::insert_many(menu_models).exec(db).await?;
    role_menu::Entity::insert_many(role_links).exec(db).await?;
    Ok(())
}

async fn seed_tasks(db: &DatabaseConnection) -> Result<(), DbErr> {
    let now = Utc::now();
    let statuses = ["todo", "in progress", "done", "canceled", "backlog"];
    let labels = ["bug", "feature", "documentation"];
    let priorities = ["low", "medium", "high"];
    let assignees = ["Alex Chen", "Jordan Wang", "Taylor Li", "Morgan Zhao", "Casey Liu"];
    let titles = [
        "Improve table column resizing",
        "Add audit trail to user updates",
        "Fix notification badge count",
        "Refactor menu adapter edge cases",
        "Document the access modes",
        "Polish dark mode contrast",
        "Support bulk task deletion",
        "Cache dashboard aggregates",
        "Expose user import endpoint",
        "Migrate settings to the API",
    ];
    let mut random = Lcg::new(998_877);

    let mut models = Vec::new();
    for index in 0..100 {
        models.push(task::ActiveModel {
            id: Set(format!("TASK-{}", 1000 + index)),
            title: Set(titles[random.usize(titles.len())].into()),
            status: Set(statuses[random.usize(statuses.len())].into()),
            label: Set(labels[random.usize(labels.len())].into()),
            priority: Set(priorities[random.usize(priorities.len())].into()),
            description: Set(format!(
                "Seeded task #{} for the shadcn-admin backlog demo.",
                index + 1
            )),
            assignee: Set(assignees[random.usize(assignees.len())].into()),
            due_date: Set(Some(now + Duration::days(random.range(1, 60)))),
            created_at: Set(now - Duration::days(random.range(1, 90))),
            updated_at: Set(now - Duration::hours(random.range(1, 200))),
        });
    }
    task::Entity::insert_many(models).exec(db).await?;
    Ok(())
}

async fn seed_apps(db: &DatabaseConnection) -> Result<(), DbErr> {
    let apps = [
        ("Telegram", false),
        ("Notion", true),
        ("Figma", true),
        ("Trello", false),
        ("Slack", false),
        ("Zoom", true),
        ("Stripe", false),
        ("Gmail", true),
        ("Medium", false),
        ("Skype", false),
        ("Docker", false),
        ("GitHub", false),
        ("GitLab", false),
        ("Discord", false),
        ("WhatsApp", false),
    ];
    let mut models = Vec::new();
    for (index, (name, connected)) in apps.into_iter().enumerate() {
        models.push(app::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            name: Set(name.into()),
            logo: Set(name.to_lowercase()),
            description_key: Set(format!("apps.descriptions.{}", name.to_lowercase())),
            connected: Set(connected),
            sort: Set(index as i64),
        });
    }
    app::Entity::insert_many(models).exec(db).await?;
    Ok(())
}

#[derive(Deserialize)]
struct ConvoFile {
    conversations: Vec<Convo>,
}

#[derive(Deserialize)]
struct Convo {
    id: String,
    profile: String,
    username: String,
    #[serde(rename = "fullName")]
    full_name: String,
    title: String,
    messages: Vec<ConvoMessage>,
}

#[derive(Deserialize)]
struct ConvoMessage {
    sender: String,
    message: String,
    timestamp: String,
}

async fn seed_chats(db: &DatabaseConnection) -> Result<(), DbErr> {
    let file: ConvoFile = serde_json::from_str(include_str!("convo.json"))
        .map_err(|error| DbErr::Custom(format!("invalid convo.json: {error}")))?;

    let mut conversations = Vec::new();
    let mut messages = Vec::new();
    for (index, convo) in file.conversations.into_iter().enumerate() {
        conversations.push(chat::ActiveModel {
            id: Set(convo.id.clone()),
            profile: Set(convo.profile),
            username: Set(convo.username),
            full_name: Set(convo.full_name),
            title: Set(convo.title),
            sort: Set(index as i64),
        });
        for message in convo.messages {
            messages.push(message::ActiveModel {
                id: sea_orm::ActiveValue::NotSet,
                conversation_id: Set(convo.id.clone()),
                sender: Set(message.sender),
                message: Set(message.message),
                sent_at: Set(parse_timestamp(&message.timestamp)),
            });
        }
    }
    chat::Entity::insert_many(conversations).exec(db).await?;
    message::Entity::insert_many(messages).exec(db).await?;
    Ok(())
}

async fn seed_notifications(db: &DatabaseConnection) -> Result<(), DbErr> {
    let now = Utc::now();
    let samples = [
        ("weeklyReport", true, "/avatars/01.png", None),
        ("reply", false, "/avatars/02.png", None),
        ("comment", false, "/avatars/03.png", None),
        ("todo", false, "/avatars/04.png", None),
        (
            "workspaceLink",
            false,
            "/avatars/05.png",
            Some("/workspace"),
        ),
        (
            "externalLink",
            false,
            "/avatars/05.png",
            Some("https://doc.vben.pro"),
        ),
    ];
    let mut models = Vec::new();
    for (index, (key, is_read, avatar, link)) in samples.into_iter().enumerate() {
        models.push(notification::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            user_id: Set(None),
            title: Set(format!("common.notifications.samples.{key}.title")),
            message: Set(format!("common.notifications.samples.{key}.message")),
            avatar: Set(avatar.into()),
            is_read: Set(is_read),
            link: Set(link.map(Into::into)),
            created_at: Set(now - Duration::hours(index as i64 + 1)),
        });
    }
    notification::Entity::insert_many(models).exec(db).await?;
    Ok(())
}

async fn seed_workspace(db: &DatabaseConnection) -> Result<(), DbErr> {
    let projects = [
        (
            "Github",
            "不要等待机会，而要创造机会。",
            "开源组",
            "2021-04-01",
            "",
            "github",
            Some("https://github.com"),
        ),
        (
            "Vue",
            "现在的你决定将来的你。",
            "算法组",
            "2021-04-01",
            "#3fb27f",
            "triangle",
            Some("https://vuejs.org"),
        ),
        (
            "Html5",
            "没有什么才能比努力更重要。",
            "上班摸鱼",
            "2021-04-01",
            "#e18525",
            "file-code",
            Some("https://developer.mozilla.org/zh-CN/docs/Web/HTML"),
        ),
        (
            "Angular",
            "热情和欲望可以突破一切难关。",
            "UI",
            "2021-04-01",
            "#bf0c2c",
            "hexagon",
            Some("https://angular.io"),
        ),
        (
            "React",
            "健康的身体是实现目标的基石。",
            "技术牛",
            "2021-04-01",
            "#00d8ff",
            "atom",
            Some("https://reactjs.org"),
        ),
        (
            "Js",
            "路是走出来的，而不是空想出来的。",
            "架构组",
            "2021-04-01",
            "#EBD94E",
            "braces",
            Some("https://developer.mozilla.org/zh-CN/docs/Web/JavaScript"),
        ),
    ];
    let mut project_models = Vec::new();
    for (index, (title, content, group, date, color, icon, url)) in
        projects.into_iter().enumerate()
    {
        project_models.push(workspace_project::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            title: Set(title.into()),
            content: Set(content.into()),
            group_name: Set(group.into()),
            date: Set(date.into()),
            color: Set(color.into()),
            icon: Set(icon.into()),
            url: Set(url.map(Into::into)),
            sort: Set(index as i64),
        });
    }
    workspace_project::Entity::insert_many(project_models)
        .exec(db)
        .await?;

    let todos = [
        (
            "审查前端代码提交",
            "审查最近提交到Git仓库的前端代码，确保代码质量和规范。",
            false,
        ),
        (
            "系统性能优化",
            "检查并优化系统性能，降低CPU使用率。",
            true,
        ),
        (
            "安全检查",
            "进行系统安全检查，确保没有安全漏洞或未授权的访问。",
            false,
        ),
        (
            "更新项目依赖",
            "更新项目中的所有npm依赖包，确保使用最新版本。",
            false,
        ),
        (
            "修复UI显示问题",
            "修复用户报告的页面UI显示问题，确保在不同浏览器中显示一致。",
            false,
        ),
    ];
    let mut todo_models = Vec::new();
    for (index, (title, content, completed)) in todos.into_iter().enumerate() {
        todo_models.push(workspace_todo::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            user_id: Set(None),
            title: Set(title.into()),
            content: Set(content.into()),
            date: Set("2024-07-30 11:00:00".into()),
            completed: Set(completed),
            sort: Set(index as i64),
        });
    }
    workspace_todo::Entity::insert_many(todo_models).exec(db).await?;

    let trends = [
        ("威廉", "威", "在 开源组 创建了项目 Vue", "刚刚"),
        ("艾文", "艾", "关注了 威廉", "1个小时前"),
        ("克里斯", "克", "发布了 个人动态", "1天前"),
        ("Vben", "Vb", "发表文章 如何编写一个Vite插件", "2天前"),
        ("皮特", "威", "回复了 杰克 的问题 如何进行项目优化？", "3天前"),
        ("杰克", "艾", "关闭了问题 如何运行项目", "1周前"),
        ("威廉", "克", "发布了 个人动态", "1周前"),
        ("威廉", "Vb", "推送了代码到 Github", "2021-04-01 20:00"),
        ("Vben", "Vb", "发表文章 如何编写使用 Admin Vben", "2021-03-01 20:00"),
    ];
    let mut trend_models = Vec::new();
    for (index, (title, avatar, content, date)) in trends.into_iter().enumerate() {
        trend_models.push(workspace_trend::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            title: Set(title.into()),
            avatar: Set(avatar.into()),
            content: Set(content.into()),
            date: Set(date.into()),
            sort: Set(index as i64),
        });
    }
    workspace_trend::Entity::insert_many(trend_models)
        .exec(db)
        .await?;
    Ok(())
}

async fn seed_metrics(db: &DatabaseConnection) -> Result<(), DbErr> {
    let now = Utc::now();
    let analytics = json!({
        "overview": [
            {"key": "users", "total": 120000, "value": 2000},
            {"key": "visits", "total": 500000, "value": 20000},
            {"key": "downloads", "total": 120000, "value": 8000},
            {"key": "usage", "total": 50000, "value": 5000}
        ],
        "trends": {
            "labels": ["6:00","7:00","8:00","9:00","10:00","11:00","12:00","13:00","14:00","15:00","16:00","17:00","18:00","19:00","20:00","21:00","22:00","23:00"],
            "visits": [111,2000,6000,16000,33333,55555,64000,33333,18000,36000,70000,42444,23222,13000,8000,4000,1200,333],
            "trends": [33,66,88,333,3333,6200,20000,3000,1200,13000,22000,11000,2221,1201,390,198,60,30]
        },
        "monthlyVisits": [3000,2000,3333,5000,3200,4200,3200,2100,3000,5100,6000,3200],
        "visitsData": {
            "indicators": ["web","mobile","ipad","client","thirdParty","other"],
            "visits": [90,50,86,40,50,20],
            "trends": [70,75,70,76,20,85]
        },
        "visitsSource": [
            {"key": "searchEngine", "value": 1048},
            {"key": "direct", "value": 735},
            {"key": "email", "value": 580},
            {"key": "affiliate", "value": 484}
        ],
        "visitsSales": [
            {"key": "outsourcing", "value": 500},
            {"key": "custom", "value": 310},
            {"key": "techSupport", "value": 274},
            {"key": "remote", "value": 400}
        ]
    });
    let workspace = json!({
        "stats": {"todo": "2/10", "project": "8", "team": "300"},
        "quickNav": [
            {"key": "home", "color": "#1fdaca", "title": "common.breadcrumb.home", "url": "/"},
            {"key": "dashboard", "color": "#bf0c2c", "title": "nav.items.dashboard", "url": "/"},
            {"key": "apps", "color": "#e18525", "title": "nav.items.apps", "url": "/apps"},
            {"key": "settings", "color": "#3fb27f", "title": "nav.items.settings", "url": "/settings"},
            {"key": "users", "color": "#4daf1bc9", "title": "nav.items.users", "url": "/users"},
            {"key": "tasks", "color": "#00d8ff", "title": "nav.items.tasks", "url": "/tasks"}
        ],
        "visitsSource": [
            {"key": "searchEngine", "value": 1048},
            {"key": "direct", "value": 735},
            {"key": "email", "value": 580},
            {"key": "affiliate", "value": 484}
        ]
    });

    let models = vec![
        metric::ActiveModel {
            key: Set("analytics".into()),
            value: Set(analytics),
            updated_at: Set(now),
        },
        metric::ActiveModel {
            key: Set("workspace".into()),
            value: Set(workspace),
            updated_at: Set(now),
        },
    ];
    metric::Entity::insert_many(models).exec(db).await?;
    Ok(())
}

async fn seed_settings(db: &DatabaseConnection) -> Result<(), DbErr> {
    let now = Utc::now();
    let notification_settings = json!({
        "accountPassword": true,
        "systemMessage": true,
        "todoTask": true
    });
    let security_settings = json!({
        "accountPassword": true,
        "securityPhone": true,
        "securityQuestion": true,
        "securityEmail": true,
        "securityMfa": false
    });
    let models = ["u-super", "u-admin", "u-user"]
        .into_iter()
        .map(|user_id| user_setting::ActiveModel {
            user_id: Set(user_id.into()),
            notification_settings: Set(notification_settings.clone()),
            security_settings: Set(security_settings.clone()),
            app_settings: Set(json!({})),
            updated_at: Set(now),
        })
        .collect::<Vec<_>>();
    user_setting::Entity::insert_many(models).exec(db).await?;
    Ok(())
}

fn parse_timestamp(value: &str) -> DateTime<Utc> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .map(|naive| naive.and_utc())
        .unwrap_or_else(|_| Utc::now())
}

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        self.0
    }

    fn usize(&mut self, max: usize) -> usize {
        if max == 0 {
            return 0;
        }
        (self.next() >> 33) as usize % max
    }

    fn range(&mut self, min: i64, max: i64) -> i64 {
        if max <= min {
            return min;
        }
        min + ((self.next() >> 33) as i64) % (max - min + 1)
    }
}
