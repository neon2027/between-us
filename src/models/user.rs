use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::console::clap;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::CallKind;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub provider: Option<Provider>,
    pub provider_id: Option<String>,
    #[default]
    pub plan: Plan,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Plus,
    Together,
}

impl Plan {
    pub const ALL: [Plan; 3] = [Plan::Free, Plan::Plus, Plan::Together];

    pub fn name(self) -> &'static str {
        match self {
            Plan::Free => "Free",
            Plan::Plus => "Plus",
            Plan::Together => "Together",
        }
    }

    pub fn can_call(self, kind: CallKind) -> bool {
        self.minutes(kind) > 0
    }

    pub fn minutes(self, kind: CallKind) -> u32 {
        match (self, kind) {
            (Plan::Free, _) => 0,
            (Plan::Plus, CallKind::Audio) => 300,
            (Plan::Plus, CallKind::Video) => 0,
            (Plan::Together, _) => 600,
        }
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
