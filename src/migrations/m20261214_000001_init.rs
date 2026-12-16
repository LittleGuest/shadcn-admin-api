use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Users::Id).string().not_null().primary_key())
                    .col(ColumnDef::new(Users::AccountNo).string().not_null().unique_key())
                    .col(ColumnDef::new(Users::Username).string().not_null().unique_key())
                    .col(ColumnDef::new(Users::FirstName).string().not_null())
                    .col(ColumnDef::new(Users::LastName).string().not_null())
                    .col(ColumnDef::new(Users::Email).string().not_null().unique_key())
                    .col(ColumnDef::new(Users::PhoneNumber).string().not_null())
                    .col(ColumnDef::new(Users::Avatar).string())
                    .col(ColumnDef::new(Users::PasswordHash).string().not_null())
                    .col(ColumnDef::new(Users::Status).string().not_null())
                    .col(ColumnDef::new(Users::Role).string().not_null())
                    .col(ColumnDef::new(Users::RealName).string().not_null())
                    .col(ColumnDef::new(Users::Introduction).text())
                    .col(ColumnDef::new(Users::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(Users::UpdatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Roles::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Roles::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(Roles::Code).string().not_null().unique_key())
                    .col(ColumnDef::new(Roles::Name).string().not_null())
                    .col(ColumnDef::new(Roles::Description).string())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(UserRoles::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(UserRoles::UserId).string().not_null())
                    .col(ColumnDef::new(UserRoles::RoleId).big_integer().not_null())
                    .primary_key(
                        Index::create()
                            .col(UserRoles::UserId)
                            .col(UserRoles::RoleId),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Menus::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Menus::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(Menus::ParentId).big_integer())
                    .col(ColumnDef::new(Menus::Name).string().not_null().unique_key())
                    .col(ColumnDef::new(Menus::Path).string().not_null())
                    .col(ColumnDef::new(Menus::Component).string())
                    .col(ColumnDef::new(Menus::Redirect).string())
                    .col(ColumnDef::new(Menus::Title).string().not_null())
                    .col(ColumnDef::new(Menus::Icon).string())
                    .col(ColumnDef::new(Menus::ActiveIcon).string())
                    .col(ColumnDef::new(Menus::Sort).big_integer().not_null().default(0))
                    .col(ColumnDef::new(Menus::Badge).string())
                    .col(ColumnDef::new(Menus::BadgeType).string())
                    .col(ColumnDef::new(Menus::BadgeVariants).string())
                    .col(ColumnDef::new(Menus::AffixTab).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::HideInMenu).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::HideChildrenInMenu).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::HideInTab).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::HideInBreadcrumb).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::IgnoreAccess).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::MaxNumOfOpenTab).big_integer())
                    .col(ColumnDef::new(Menus::IframeSrc).string())
                    .col(ColumnDef::new(Menus::MenuVisibleWithForbidden).boolean().not_null().default(false))
                    .col(ColumnDef::new(Menus::ForbiddenRoles).json().not_null())
                    .col(ColumnDef::new(Menus::Status).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(RoleMenus::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(RoleMenus::RoleId).big_integer().not_null())
                    .col(ColumnDef::new(RoleMenus::MenuId).big_integer().not_null())
                    .primary_key(
                        Index::create()
                            .col(RoleMenus::RoleId)
                            .col(RoleMenus::MenuId),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Tasks::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Tasks::Id).string().not_null().primary_key())
                    .col(ColumnDef::new(Tasks::Title).string().not_null())
                    .col(ColumnDef::new(Tasks::Status).string().not_null())
                    .col(ColumnDef::new(Tasks::Label).string().not_null())
                    .col(ColumnDef::new(Tasks::Priority).string().not_null())
                    .col(ColumnDef::new(Tasks::Description).text().not_null())
                    .col(ColumnDef::new(Tasks::Assignee).string().not_null())
                    .col(ColumnDef::new(Tasks::DueDate).timestamp_with_time_zone())
                    .col(ColumnDef::new(Tasks::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(Tasks::UpdatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Apps::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Apps::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(Apps::Name).string().not_null().unique_key())
                    .col(ColumnDef::new(Apps::Logo).string().not_null())
                    .col(ColumnDef::new(Apps::DescriptionKey).string().not_null())
                    .col(ColumnDef::new(Apps::Connected).boolean().not_null().default(false))
                    .col(ColumnDef::new(Apps::Sort).big_integer().not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Conversations::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Conversations::Id).string().not_null().primary_key())
                    .col(ColumnDef::new(Conversations::Profile).string().not_null())
                    .col(ColumnDef::new(Conversations::Username).string().not_null())
                    .col(ColumnDef::new(Conversations::FullName).string().not_null())
                    .col(ColumnDef::new(Conversations::Title).string().not_null())
                    .col(ColumnDef::new(Conversations::Sort).big_integer().not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Messages::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Messages::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(Messages::ConversationId).string().not_null())
                    .col(ColumnDef::new(Messages::Sender).string().not_null())
                    .col(ColumnDef::new(Messages::Message).text().not_null())
                    .col(ColumnDef::new(Messages::SentAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Notifications::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Notifications::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(Notifications::UserId).string())
                    .col(ColumnDef::new(Notifications::Title).string().not_null())
                    .col(ColumnDef::new(Notifications::Message).text().not_null())
                    .col(ColumnDef::new(Notifications::Avatar).string().not_null())
                    .col(ColumnDef::new(Notifications::IsRead).boolean().not_null().default(false))
                    .col(ColumnDef::new(Notifications::Link).string())
                    .col(ColumnDef::new(Notifications::CreatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(VerificationCodes::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(VerificationCodes::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(VerificationCodes::Target).string().not_null())
                    .col(ColumnDef::new(VerificationCodes::Purpose).string().not_null())
                    .col(ColumnDef::new(VerificationCodes::Code).string().not_null())
                    .col(ColumnDef::new(VerificationCodes::ExpiresAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(VerificationCodes::Used).boolean().not_null().default(false))
                    .col(ColumnDef::new(VerificationCodes::CreatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(DashboardMetrics::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(DashboardMetrics::Key).string().not_null().primary_key())
                    .col(ColumnDef::new(DashboardMetrics::Value).json().not_null())
                    .col(ColumnDef::new(DashboardMetrics::UpdatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(WorkspaceProjects::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkspaceProjects::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkspaceProjects::Title).string().not_null())
                    .col(ColumnDef::new(WorkspaceProjects::Content).string().not_null())
                    .col(ColumnDef::new(WorkspaceProjects::GroupName).string().not_null())
                    .col(ColumnDef::new(WorkspaceProjects::Date).string().not_null())
                    .col(ColumnDef::new(WorkspaceProjects::Color).string().not_null())
                    .col(ColumnDef::new(WorkspaceProjects::Icon).string().not_null())
                    .col(ColumnDef::new(WorkspaceProjects::Url).string())
                    .col(ColumnDef::new(WorkspaceProjects::Sort).big_integer().not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(WorkspaceTodos::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkspaceTodos::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkspaceTodos::UserId).string())
                    .col(ColumnDef::new(WorkspaceTodos::Title).string().not_null())
                    .col(ColumnDef::new(WorkspaceTodos::Content).string().not_null())
                    .col(ColumnDef::new(WorkspaceTodos::Date).string().not_null())
                    .col(ColumnDef::new(WorkspaceTodos::Completed).boolean().not_null().default(false))
                    .col(ColumnDef::new(WorkspaceTodos::Sort).big_integer().not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(WorkspaceTrends::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(WorkspaceTrends::Id).big_integer().auto_increment().primary_key())
                    .col(ColumnDef::new(WorkspaceTrends::Title).string().not_null())
                    .col(ColumnDef::new(WorkspaceTrends::Avatar).string().not_null())
                    .col(ColumnDef::new(WorkspaceTrends::Content).text().not_null())
                    .col(ColumnDef::new(WorkspaceTrends::Date).string().not_null())
                    .col(ColumnDef::new(WorkspaceTrends::Sort).big_integer().not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(UserSettings::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(UserSettings::UserId).string().not_null().primary_key())
                    .col(ColumnDef::new(UserSettings::NotificationSettings).json().not_null())
                    .col(ColumnDef::new(UserSettings::SecuritySettings).json().not_null())
                    .col(ColumnDef::new(UserSettings::AppSettings).json().not_null())
                    .col(ColumnDef::new(UserSettings::UpdatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(QrLoginSessions::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(QrLoginSessions::Id).string().not_null().primary_key())
                    .col(ColumnDef::new(QrLoginSessions::Status).string().not_null())
                    .col(ColumnDef::new(QrLoginSessions::UserId).string())
                    .col(ColumnDef::new(QrLoginSessions::Token).string())
                    .col(ColumnDef::new(QrLoginSessions::ExpiresAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(QrLoginSessions::CreatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_messages_conversation")
                    .table(Messages::Table)
                    .col(Messages::ConversationId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_notifications_user")
                    .table(Notifications::Table)
                    .col(Notifications::UserId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_verification_target")
                    .table(VerificationCodes::Table)
                    .col(VerificationCodes::Target)
                    .col(VerificationCodes::Purpose)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for table in [
            QrLoginSessions::Table.into_iden(),
            UserSettings::Table.into_iden(),
            WorkspaceTrends::Table.into_iden(),
            WorkspaceTodos::Table.into_iden(),
            WorkspaceProjects::Table.into_iden(),
            DashboardMetrics::Table.into_iden(),
            VerificationCodes::Table.into_iden(),
            Notifications::Table.into_iden(),
            Messages::Table.into_iden(),
            Conversations::Table.into_iden(),
            Apps::Table.into_iden(),
            Tasks::Table.into_iden(),
            RoleMenus::Table.into_iden(),
            Menus::Table.into_iden(),
            UserRoles::Table.into_iden(),
            Roles::Table.into_iden(),
            Users::Table.into_iden(),
        ] {
            manager
                .drop_table(Table::drop().table(table).if_exists().to_owned())
                .await?;
        }
        Ok(())
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    AccountNo,
    Username,
    FirstName,
    LastName,
    Email,
    PhoneNumber,
    Avatar,
    PasswordHash,
    Status,
    Role,
    RealName,
    Introduction,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Roles {
    Table,
    Id,
    Code,
    Name,
    Description,
}

#[derive(DeriveIden)]
enum UserRoles {
    Table,
    UserId,
    RoleId,
}

#[derive(DeriveIden)]
enum Menus {
    Table,
    Id,
    ParentId,
    Name,
    Path,
    Component,
    Redirect,
    Title,
    Icon,
    ActiveIcon,
    Sort,
    Badge,
    BadgeType,
    BadgeVariants,
    AffixTab,
    HideInMenu,
    HideChildrenInMenu,
    HideInTab,
    HideInBreadcrumb,
    IgnoreAccess,
    MaxNumOfOpenTab,
    IframeSrc,
    MenuVisibleWithForbidden,
    ForbiddenRoles,
    Status,
}

#[derive(DeriveIden)]
enum RoleMenus {
    Table,
    RoleId,
    MenuId,
}

#[derive(DeriveIden)]
enum Tasks {
    Table,
    Id,
    Title,
    Status,
    Label,
    Priority,
    Description,
    Assignee,
    DueDate,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Apps {
    Table,
    Id,
    Name,
    Logo,
    DescriptionKey,
    Connected,
    Sort,
}

#[derive(DeriveIden)]
enum Conversations {
    Table,
    Id,
    Profile,
    Username,
    FullName,
    Title,
    Sort,
}

#[derive(DeriveIden)]
enum Messages {
    Table,
    Id,
    ConversationId,
    Sender,
    Message,
    SentAt,
}

#[derive(DeriveIden)]
enum Notifications {
    Table,
    Id,
    UserId,
    Title,
    Message,
    Avatar,
    IsRead,
    Link,
    CreatedAt,
}

#[derive(DeriveIden)]
enum VerificationCodes {
    Table,
    Id,
    Target,
    Purpose,
    Code,
    ExpiresAt,
    Used,
    CreatedAt,
}

#[derive(DeriveIden)]
enum DashboardMetrics {
    Table,
    Key,
    Value,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum WorkspaceProjects {
    Table,
    Id,
    Title,
    Content,
    GroupName,
    Date,
    Color,
    Icon,
    Url,
    Sort,
}

#[derive(DeriveIden)]
enum WorkspaceTodos {
    Table,
    Id,
    UserId,
    Title,
    Content,
    Date,
    Completed,
    Sort,
}

#[derive(DeriveIden)]
enum WorkspaceTrends {
    Table,
    Id,
    Title,
    Avatar,
    Content,
    Date,
    Sort,
}

#[derive(DeriveIden)]
enum UserSettings {
    Table,
    UserId,
    NotificationSettings,
    SecuritySettings,
    AppSettings,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum QrLoginSessions {
    Table,
    Id,
    Status,
    UserId,
    Token,
    ExpiresAt,
    CreatedAt,
}
