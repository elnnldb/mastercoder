//! Lab 01-02 — Sealed modules (trait sealing sketch)
//!
//! **WHY:** Some traits must stay crate-controlled so you can add methods later
//! without a SemVer major. Sealing is a documented compatibility tool.
//! **WORKED EXAMPLE:** sealed trait via private supertrait; only crate impls.
//! **HARD MODE:** rebuild; explain sealed vs `#[non_exhaustive]`.

mod private {
    pub trait Sealed {}
}

pub trait SdkExtension: private::Sealed {
    fn name(&self) -> &str;
}

pub struct RetryExt;
impl private::Sealed for RetryExt {}
impl SdkExtension for RetryExt {
    fn name(&self) -> &str {
        "retry"
    }
}

pub struct MetricsExt;
impl private::Sealed for MetricsExt {}
impl SdkExtension for MetricsExt {
    fn name(&self) -> &str {
        "metrics"
    }
}

pub fn extension_names(exts: &[&dyn SdkExtension]) -> Vec<String> {
    exts.iter().map(|e| e.name().to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_impls_work() {
        let names = extension_names(&[&RetryExt, &MetricsExt]);
        assert_eq!(names, vec!["retry".to_string(), "metrics".to_string()]);
    }

    #[test]
    fn sealed_is_object_safe_enough() {
        let e: &dyn SdkExtension = &RetryExt;
        assert_eq!(e.name(), "retry");
    }
}
