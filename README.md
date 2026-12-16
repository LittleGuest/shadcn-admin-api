# shadcn-admin-api

`shadcn-admin` 的 Rust 后端：Axum + sea-orm + sa-token-rust，开发默认 SQLite，生产可切 PostgreSQL。

## 启动

```bash
cargo run
```

首次启动会自动建表并写入演示数据，默认监听 `127.0.0.1:8080`，数据库文件为 `shadcn-admin.db`。

演示账号（密码均为 `12345678`）：

| 账号              | 角色    |
| ----------------- | ------- |
| super@example.com | `super` |
| admin@example.com | `admin` |
| user@example.com  | `user`  |

## 环境变量

| 变量               | 默认值                             | 说明                                      |
| ------------------ | ---------------------------------- | ----------------------------------------- |
| `DATABASE_URL`     | `sqlite://shadcn-admin.db?mode=rwc`| 生产示例：`postgres://user:pass@host/db`  |
| `SERVER_ADDR`      | `127.0.0.1:8080`                   | 监听地址                                  |
| `CORS_ORIGINS`     | 本地 5173 / 4173                   | 逗号分隔                                  |
| `SA_TOKEN_TIMEOUT` | `86400`                            | 会话秒数，请求时自动续期                  |
| `FRONTEND_URL`     | `http://localhost:5173`            | 扫码登录票据里的前端地址                  |
| `EXPOSE_DEV_CODES` | `true`                             | 响应中返回 OTP / 短信验证码（仅演示）     |
| `SEED_DATA`        | `true`                             | 空库时写入演示数据                        |

切换 PostgreSQL 只需替换 `DATABASE_URL`，同一套迁移与实体同时兼容 SQLite / PostgreSQL。

## 接口

统一响应 `{ "code": 0, "data": ..., "message": "ok" }`，认证使用 `Authorization: Bearer <token>`。

| 模块     | 路由                                                                                               |
| -------- | -------------------------------------------------------------------------------------------------- |
| 认证     | `POST /api/auth/login`、`register`、`logout`、`refresh`、`forgot-password`、`otp/verify`、`sms/send`、`code-login`、`qrcode`、`qrcode/{id}`、`qrcode/{id}/confirm`；`GET /api/auth/me`、`codes` |
| 菜单     | `GET /api/menu/all`（按角色从 `menus` / `role_menus` 下发）                                          |
| 用户     | `GET/POST /api/users`、`POST /api/users/invite`、`PATCH/DELETE /api/users/{id}`                      |
| 任务     | `GET/POST /api/tasks`、`PATCH/DELETE /api/tasks/{id}`、`POST /api/tasks/import`、`POST /api/tasks/bulk-delete` |
| 应用     | `GET /api/apps`、`PATCH /api/apps/{id}/connection`                                                  |
| 聊天     | `GET/POST /api/chats/conversations`、`POST /api/chats/conversations/{id}/messages`                   |
| 通知     | `GET/DELETE /api/notifications`、`PATCH /api/notifications/{id}/read`、`POST /api/notifications/read-all` |
| 仪表盘   | `GET /api/dashboard/analytics`、`GET /api/dashboard/workspace`、`PATCH /api/workspace/todos/{id}`    |
| 个人资料 | `GET/PATCH /api/profile`、`PATCH /api/profile/password`、`PATCH /api/profile/settings`               |

## 说明

- 密码使用 Argon2 哈希；sa-token 默认内存存储，重启后需要重新登录，多实例部署请切换 Redis / 数据库存储。
- OTP 与短信验证码未接邮件 / 短信网关，`EXPOSE_DEV_CODES=true` 时通过 `devCode` 返回；生产请关闭。
- 种子数据包含 500 个用户、100 个任务、聊天会话、通知、菜单树以及仪表盘数据集。
