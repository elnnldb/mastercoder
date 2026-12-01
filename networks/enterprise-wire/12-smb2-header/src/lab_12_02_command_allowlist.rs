//! Lab 12-02 — SMB2 command allowlist
//!
//! **WHY:** Blocking exotic ops limits lateral movement via file shares.
//! **WORKED EXAMPLE:** Allow negotiate/session/tree/query only.
//! **HARD MODE:** Wipe; rebuild `smb2_command_allowed`.

pub const SMB2_NEGOTIATE: u16 = 0;
pub const SMB2_SESSION_SETUP: u16 = 1;
pub const SMB2_TREE_CONNECT: u16 = 3;

pub fn smb2_command_allowed(cmd: u16, allow: &[u16]) -> bool {
    allow.iter().any(|c| *c == cmd)
}

pub fn admit_smb2_command(cmd: u16, allow: &[u16]) -> Result<(), &'static str> {
    if !smb2_command_allowed(cmd, allow) {
        return Err("deny-command");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_negotiate() {
        assert!(admit_smb2_command(SMB2_NEGOTIATE, &[0, 1, 3]).is_ok());
    }

    #[test]
    fn deny_ioctl() {
        assert_eq!(admit_smb2_command(11, &[0, 1, 3]), Err("deny-command"));
    }
}
