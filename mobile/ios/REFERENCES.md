# iOS — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| Track-wide UX | [Apple Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/) | Interaction & visual norms |
| 00 Mindset / sandbox | Apple Platform Security / App Sandbox docs | Entitlements model |
| 01–04 Lifecycle / UI | UIKit / SwiftUI docs on [Apple Developer](https://developer.apple.com/documentation/) | Scene lifecycle, state |
| 05 Networking | [URLSession](https://developer.apple.com/documentation/foundation/urlsession); [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) HTTP | |
| Auth labs (when present) | [RFC 8252](https://www.rfc-editor.org/rfc/rfc8252) OAuth 2.0 for Native Apps; [RFC 6749](https://www.rfc-editor.org/rfc/rfc6749) | ASWebAuthenticationSession patterns |
| 06 / 13 Keychain & ATS | [App Transport Security](https://developer.apple.com/documentation/security/preventing_insecure_network_connections); Keychain Services docs | ATS is Apple policy + plist |
| 07 Concurrency | Swift concurrency language guide / Evolution SE-* | Actors on Apple platforms |
| 09 Push | Apple Push Notification service docs | Payload size / priorities |
| 10 a11y / l10n | HIG Accessibility; [WCAG 2.2](https://www.w3.org/TR/WCAG22/) as cross-ref | VoiceOver expectations |
| 13 Security | ATS docs; Keychain; Local Authentication | |
| 15 App Store | [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/) | Shipping gate |
| 16 Crash symbolicate | Apple crash / dSYM docs (industry) | Address→symbol façade (sketch) |
| Privacy | App Privacy Details / Nutrition Labels docs; [GDPR](https://gdpr.eu/) when applicable | Policy + engineering |
| Language floor | Sibling [`swift/REFERENCES.md`](../../languages/swift/REFERENCES.md) | |

**PRIMARY:** [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/) + [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/); ATS / security Apple docs for module 13.
