use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    #[auth(username)]
    pub username: Option<String>,
    #[default]
    pub email: Option<String>,
    #[default]
    pub is_admin: bool,
    #[default]
    pub is_locked: bool,
    #[default]
    #[serde(skip)]
    pub session_version: u64,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub const AUTH_SESSION_VERSION: &str = "auth_session_version";

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn access_admin(user: &User, _: &User) -> bool {
        user.is_admin && !user.is_locked
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
