use shared_types::ServerRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleIdentity(ServerRole);

impl RoleIdentity {
    pub const fn device() -> Self {
        Self(ServerRole::Device)
    }

    pub const fn role(self) -> ServerRole {
        self.0
    }
}
