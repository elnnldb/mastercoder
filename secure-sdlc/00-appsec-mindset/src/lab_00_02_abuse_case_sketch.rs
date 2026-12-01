//! Lab 00-02 — Abuse case sketch from happy path
//!
//! **WHY:** Every user story has an abuse case; write it before code.
//! **WORKED EXAMPLE:** "User resets password" → attacker floods reset emails.
//! **HARD MODE:** Derive abuse cases for three stories without looking.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserStory {
    pub actor: &'static str,
    pub action: &'static str,
    pub goal: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbuseCase {
    pub story_action: &'static str,
    pub attacker_goal: &'static str,
    pub misuse: &'static str,
}

pub fn abuse_for(story: &UserStory) -> AbuseCase {
    match story.action {
        "reset_password" => AbuseCase {
            story_action: story.action,
            attacker_goal: "account_takeover_or_inbox_flood",
            misuse: "enumerate_emails_and_spam_reset",
        },
        "upload_avatar" => AbuseCase {
            story_action: story.action,
            attacker_goal: "malware_hosting_or_xss",
            misuse: "upload_executable_or_script_payload",
        },
        "export_report" => AbuseCase {
            story_action: story.action,
            attacker_goal: "data_exfiltration",
            misuse: "export_other_tenants_data",
        },
        _ => AbuseCase {
            story_action: story.action,
            attacker_goal: "unauthorized_use",
            misuse: "bypass_intended_constraints",
        },
    }
}

pub fn sketch_set() -> Vec<(UserStory, AbuseCase)> {
    let stories = [
        UserStory {
            actor: "user",
            action: "reset_password",
            goal: "regain_access",
        },
        UserStory {
            actor: "user",
            action: "upload_avatar",
            goal: "personalize_profile",
        },
        UserStory {
            actor: "analyst",
            action: "export_report",
            goal: "share_metrics",
        },
    ];
    stories
        .into_iter()
        .map(|s| {
            let a = abuse_for(&s);
            (s, a)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_has_flood_abuse() {
        let s = UserStory {
            actor: "user",
            action: "reset_password",
            goal: "regain_access",
        };
        let a = abuse_for(&s);
        assert!(a.misuse.contains("spam_reset") || a.misuse.contains("enumerate"));
    }

    #[test]
    fn sketch_covers_three() {
        assert_eq!(sketch_set().len(), 3);
        let export = sketch_set()
            .into_iter()
            .find(|(s, _)| s.action == "export_report")
            .unwrap();
        assert_eq!(export.1.attacker_goal, "data_exfiltration");
    }
}
