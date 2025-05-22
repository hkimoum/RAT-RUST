use serde::{Serialize, Deserialize};
use std::net::IpAddr;

#[derive(Serialize, Deserialize, Debug)]
pub struct ClientInfo {
    pub username: String,
    pub hostname: String,
    pub ip: IpAddr,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_status: Option<i32>,
    pub error: Option<String>,
}