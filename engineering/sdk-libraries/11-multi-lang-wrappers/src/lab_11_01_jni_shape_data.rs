//! Lab 11-01 — JNI shape as data (not full JNI)
//!
//! **WHY:** Multi-lang wrappers start from a binding *shape*: class, methods,
//! JNI signatures — before writing JVM glue.
//! **WORKED EXAMPLE:** JniMethod descriptors + JNI mangled name sketch.
//! **HARD MODE:** rebuild; map Rust types → JNI type codes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JniMethod {
    pub rust_fn: String,
    pub java_class: String,
    pub java_method: String,
    pub jni_sig: String,
}

pub fn jni_type(rust_ty: &str) -> Option<&'static str> {
    match rust_ty {
        "i32" | "u32" => Some("I"),
        "i64" | "u64" => Some("J"),
        "bool" => Some("Z"),
        "()" | "void" => Some("V"),
        "String" => Some("Ljava/lang/String;"),
        _ => None,
    }
}

pub fn jni_symbol(java_class: &str, java_method: &str) -> String {
    let class = java_class.replace('.', "_");
    format!("Java_{class}_{java_method}")
}

pub fn method_sig(args: &[&str], ret: &str) -> Option<String> {
    let mut s = String::from("(");
    for a in args {
        s.push_str(jni_type(a)?);
    }
    s.push(')');
    s.push_str(jni_type(ret)?);
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        assert_eq!(jni_type("i32"), Some("I"));
        assert_eq!(
            method_sig(&["i32", "String"], "i32").as_deref(),
            Some("(ILjava/lang/String;)I")
        );
        assert_eq!(
            jni_symbol("com.acme.Sdk", "version"),
            "Java_com_acme_Sdk_version"
        );
    }
}
