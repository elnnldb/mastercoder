pub fn is_image_ref(kind: &str) -> bool {
    matches!(kind, "image" | "Image")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(is_image_ref("image")); }
    #[test]
    fn n() { assert!(!is_image_ref("container")); }
}
