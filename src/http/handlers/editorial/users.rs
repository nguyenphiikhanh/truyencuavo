use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{AdminAuditLog, User};

#[derive(serde::Serialize)]
struct ManagedUser {
    id: u64,
    name: String,
    username: Option<String>,
    is_admin: bool,
    is_locked: bool,
}

#[laravel::query]
pub struct UserFilters {
    q: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UserUpdate {
    is_locked: bool,
    is_admin: bool,
}

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let search: String = filters.q.unwrap_or_default().trim().chars().take(100).collect();
    let mut query = User::query();
    if !search.is_empty() {
        query = query.filter(User::name.contains(&search) | User::username.contains(&search));
    }
    let accounts = query
        .order_by(User::id.desc())
        .paginate(24)
        .await?
        .with_query_string()
        .map(|user| ManagedUser {
            id: user.id,
            name: user.name,
            username: user.username,
            is_admin: user.is_admin,
            is_locked: user.is_locked,
        });
    Ok(inertia::render("Editorial/Users", props! { accounts, search }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<UserUpdate>,
) -> laravel::Result<Redirect> {
    laravel::db::transaction(async |_| {
        let admins = User::query()
            .filter(User::is_admin.eq(true) & User::is_locked.eq(false))
            .order_by(User::id)
            .lock_for_update()
            .get()
            .await?;
        if !admins
            .iter()
            .any(|admin| admin.id == actor.id && admin.session_version == actor.session_version)
        {
            return Err(laravel::abort(403));
        }

        let mut account = User::query()
            .filter(User::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if admins.len() == 1 && admins[0].id == account.id && (input.is_locked || !input.is_admin) {
            laravel::validation::invalid!(is_admin => "Cần giữ ít nhất một Admin đang hoạt động.");
        }

        let lock_changed = account.is_locked != input.is_locked;
        let role_changed = account.is_admin != input.is_admin;
        if lock_changed || role_changed {
            let session_version = account.session_version + u64::from(lock_changed && input.is_locked);
            update!(account {
                is_admin: input.is_admin,
                is_locked: input.is_locked,
                session_version
            })
            .await?;

            if lock_changed {
                let action = if input.is_locked {
                    "user_locked"
                } else {
                    "user_unlocked"
                };
                AdminAuditLog::record(actor.id, action, "user", account.id).await?;
            }
            if role_changed {
                let action = if input.is_admin {
                    "admin_granted"
                } else {
                    "admin_revoked"
                };
                AdminAuditLog::record(actor.id, action, "user", account.id).await?;
            }
        }

        Ok(())
    })
    .await?;

    inertia::flash("adminStatus", "Đã cập nhật tài khoản.")?;
    Ok(Redirect::back())
}
