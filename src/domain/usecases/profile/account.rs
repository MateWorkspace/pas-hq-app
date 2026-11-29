use crate::domain::models::{AppContext, entity::User};

use super::super::UsecaseFuture;

/// A signed-in user editing their own record.
///
/// The target user comes from the authenticated session, never from the request, so
/// a caller cannot edit another account. Role and active state are not editable
/// here; those are administrative operations.
pub trait ManageAccount: Send + Sync {
    fn get_account<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, AccountDetail>;

    fn update_account<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateAccount,
    ) -> UsecaseFuture<'a, AccountDetail>;
}

/// The caller's identity plus everything the account page reads.
///
/// One value rather than three calls: the page shows the profile, the credential
/// fields, and the avatar together, and a partial load would render half an
/// account as if the other half were empty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountDetail {
    pub user: User,
    /// `None` for an account with no credential record.
    pub credentials: Option<crate::domain::models::entity::BaseAuth>,
    /// A presigned URL, or `None` when there is no avatar. Never stored.
    pub avatar_url: Option<String>,
}

/// Fields left `None` are unchanged.
///
/// `avatar_path` is deliberately absent: the key is owned by the avatar usecase,
/// so a client cannot point an account at an object it does not own.
///
/// The contact fields travel here rather than in a second operation because the
/// account page edits them in one form, and a partial save would leave the person
/// unsure which half applied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateAccount {
    pub name: Option<String>,
    pub bio: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}
