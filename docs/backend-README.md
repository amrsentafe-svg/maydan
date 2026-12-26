# ESIS backend

The backend is a Rust/Axum service for operations that clients must not perform with Supabase service-role access. Its PostgreSQL connection uses the `postgres` superuser, so protected handlers enforce permissions in application code.

## Run locally

Install the Rust toolchain, make the Supabase database and GoTrue/Storage endpoints reachable, then set the variables listed below in your shell. `backend/.env.example` is a template; the service reads environment variables directly and does not load `.env` files.

From `backend/`:

```powershell
cargo run
```

The service listens on `PORT` (default template: `8080`). For local development, set `DATABASE_URL` to a reachable PostgreSQL URL and point `SUPABASE_URL` and `SUPABASE_PUBLIC_URL` to the appropriate internal and client-visible Supabase addresses.

Run formatting, tests, and lint checks with:

```powershell
cargo fmt -- --check
cargo test
cargo clippy -- -D warnings
```

## Environment variables

| Variable | Purpose |
| --- | --- |
| `PORT` | HTTP listen port |
| `RUST_LOG` | Optional tracing filter, for example `info` (defaults to `info`) |
| `DATABASE_URL` | PostgreSQL connection string |
| `SUPABASE_URL` | Internal Supabase URL used by GoTrue and Storage requests |
| `SUPABASE_PUBLIC_URL` | Public Supabase URL used in signed URLs returned to clients |
| `SUPABASE_JWT_SECRET` | HS256 JWT verification secret |
| `SUPABASE_SERVICE_ROLE_KEY` | Service-role key for GoTrue admin and private Storage operations |
| `STORAGE_BUCKET` | Private Storage bucket name |
| `MAX_UPLOAD_MB` | Maximum upload size in MB for admin, sales, and site users |
| `CLIENT_MAX_UPLOAD_MB` | Maximum upload size in MB for clients (default: `10`) |
| `CLIENT_PROJECT_QUOTA_MB` | Maximum combined client upload size per project in MB (default: `50`) |
| `ALLOWED_ORIGINS` | Comma-separated exact browser origins allowed by CORS |

`MAX_UPLOAD_MB` and all other non-defaulted service configuration variables are required at startup; `RUST_LOG` and the two client upload limits are optional. Never expose the service-role key or JWT secret to clients.

## Endpoints

All endpoints except `GET /health` require `Authorization: Bearer <Supabase JWT>`.

| Method | Path | Access |
| --- | --- | --- |
| `GET` | `/health` | Public |
| `GET` | `/me` | Authenticated user |
| `GET` | `/admin/users` | Admin |
| `POST` | `/admin/users` | Admin; creates GoTrue user and profile |
| `PATCH` | `/admin/users/:id` | Admin |
| `DELETE` | `/admin/users/:id` | Admin; refuses deletion of self or users referenced by work records |
| `POST` | `/admin/users/:id/password` | Admin |
| `POST` | `/projects/:id/files/upload-url` | Admin, assigned site member, project sales owner, or project client |
| `GET` | `/admin/storage-usage` | Admin |
| `GET` | `/files/:id/download-url` | Admin, assigned site member, project sales owner, or eligible project client |
| `DELETE` | `/files/:id` | Admin |
| `PATCH` | `/projects/:id/status` | Admin |

Deleting a user refuses the operation when that user is referenced by a work-history table. The database check includes `e_daily_reports.author_id`, `e_expenses.user_id`, `e_project_files.uploaded_by`, `e_needs_requests.requested_by`, `e_project_notes.author_id`, `e_inspections.inspector_id`, `e_tool_custody.user_id`, and `e_projects.created_by`. If `e_evaluations` exists, it also checks `e_evaluations.user_id` and `e_evaluations.evaluator_id`.

The backend role `esis_backend` needs `USAGE` on the `public` schema, `SELECT` on the work-history tables checked above, and `DELETE` on `e_project_assignments` and `e_profiles`. The backend checks these privileges during startup. The baseline grant statements are:

```sql
GRANT USAGE ON SCHEMA public TO esis_backend;
GRANT SELECT ON TABLE
  public.e_daily_reports,
  public.e_expenses,
  public.e_project_files,
  public.e_needs_requests,
  public.e_project_notes,
  public.e_inspections,
  public.e_tool_custody,
  public.e_projects
TO esis_backend;
-- If public.e_evaluations exists:
GRANT SELECT ON TABLE public.e_evaluations TO esis_backend;
GRANT DELETE ON TABLE
  public.e_project_assignments,
  public.e_profiles
TO esis_backend;
```

The upload URL request requires `name`, `kind`, and `size` (bytes). Allowed kinds are `photo`, `pdf`, `dwg`, `other`, `visit_order`, `goods_list`, `accounting_approval`, `report_photo`, and `handover_receipt`. Sales documents require the project sales owner, report photos and handover receipts may be uploaded by any assigned site member or an admin, and generic files may be uploaded by an assigned site member, project sales owner, or admin. Clients may upload only PDF, photo, and other files with PDF/JPG/JPEG/PNG/WebP extensions, and their uploads are forced visible to the client.

Client uploads are limited by `CLIENT_MAX_UPLOAD_MB` and a per-project quota of `CLIENT_PROJECT_QUOTA_MB`. Other callers are limited by `MAX_UPLOAD_MB`. File upload URL responses include the caller's `max_upload_mb`; the client should enforce it before uploading. `report_photo` uploads may include a `report_id`, which must reference a report for the same project. A project cannot transition to `delivered` without a `handover_receipt`.

The bucket must also be configured with the desired size limit in Supabase Storage.
