//! Lab 00-01 — OTP/CAPTCHA threat boundary
//! Failure modes: treat-otp-as-password · captcha-solver-scope · empty-purpose

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control { Hotp, Totp, Captcha, Password }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose { SecondFactor, BotGate, PrimaryAuth }

pub fn allowed(control: Control, purpose: Purpose) -> Result<(), &'static str> {
    match (control, purpose) {
        (Control::Password, Purpose::PrimaryAuth) => Ok(()),
        (Control::Hotp | Control::Totp, Purpose::SecondFactor) => Ok(()),
        (Control::Captcha, Purpose::BotGate) => Ok(()),
        (Control::Hotp | Control::Totp, Purpose::PrimaryAuth) => Err("otp-not-primary"),
        (Control::Hotp | Control::Totp, Purpose::BotGate) => Err("otp-not-bot-gate"),
        (Control::Captcha, Purpose::PrimaryAuth | Purpose::SecondFactor) => Err("captcha-not-authn"),
        (Control::Password, Purpose::SecondFactor | Purpose::BotGate) => Err("password-wrong-purpose"),
    }
}

pub fn parse_purpose(s: &str) -> Result<Purpose, &'static str> {
    match s {
        "2fa" | "second-factor" => Ok(Purpose::SecondFactor),
        "bot" | "bot-gate" => Ok(Purpose::BotGate),
        "primary" => Ok(Purpose::PrimaryAuth),
        "" => Err("empty-purpose"),
        _ => Err("unknown-purpose"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        assert!(allowed(Control::Totp, Purpose::SecondFactor).is_ok());
        assert_eq!(allowed(Control::Totp, Purpose::PrimaryAuth), Err("otp-not-primary"));
        assert_eq!(allowed(Control::Captcha, Purpose::SecondFactor), Err("captcha-not-authn"));
    }
    #[test]
    fn parse() {
        assert_eq!(parse_purpose("bot").unwrap(), Purpose::BotGate);
        assert_eq!(parse_purpose(""), Err("empty-purpose"));
    }
}
