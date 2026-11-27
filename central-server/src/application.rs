use shared_types::{HealthResponse, ReadyResponse};

use crate::domain::RoleIdentity;

#[derive(Debug, Clone, Copy)]
pub struct StatusService {
    role: RoleIdentity,
}

impl StatusService {
    pub const fn new(role: RoleIdentity) -> Self {
        Self { role }
    }

    pub fn health(&self) -> HealthResponse {
        HealthResponse {
            role: self.role.role(),
            status: "ok".to_string(),
        }
    }

    pub fn ready(&self) -> ReadyResponse {
        ReadyResponse {
            role: self.role.role(),
            ready: true,
        }
    }
}
