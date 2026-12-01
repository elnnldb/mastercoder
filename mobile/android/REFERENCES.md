# Android — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| Track-wide compatibility | [Android CDD](https://source.android.com/docs/compatibility/cdd) (Compatibility Definition Document) | What “Android” devices must provide |
| 00–01 Process / lifecycle | [Android developers — App lifecycle](https://developer.android.com/guide/components/activities/activity-lifecycle) | Process importance / state |
| 02 Compose | [Jetpack Compose guidelines](https://developer.android.com/jetpack/compose); Compose API guidelines | State holders / recomposition |
| 03–04 Architecture | [Guide to app architecture](https://developer.android.com/topic/architecture); Jetpack ViewModel | Official architecture guidance |
| 05 Coroutines / Flow | Kotlin coroutines; [`kotlinx.coroutines`](https://kotlinlang.org/docs/coroutines-guide.html) | See also [`kotlin/REFERENCES.md`](../../languages/kotlin/REFERENCES.md) |
| 06 Networking | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110); OkHttp/Retrofit as libraries | Prefer clear HTTP semantics |
| 08 Background | [Background work overview](https://developer.android.com/guide/background); WorkManager docs | OS background limits |
| 09 Notifications | Notification docs; [Notification channels](https://developer.android.com/develop/ui/views/notifications) | |
| 10 Permissions / privacy | Permission model docs; Play User Data policies | Runtime permissions |
| 11 Clean / MVI | Architecture guide + community MVI patterns | MVI is pattern, not CDD |
| 13 Security / Keystore | [Android Keystore](https://developer.android.com/privacy-and-security/keystore); Security best practices | Hardware-backed keys when available |
| 14 ANR / crash | StrictMode / vitals docs | Play vitals thresholds |
| 15 Play delivery | [Google Play policies](https://play.google.com/about/developer-content-policy/); Play Console delivery docs | Staged rollouts |
| 16 Crash symbolicate | R8/ProGuard mapping docs (industry) | Mapping parse + retrace façade |
| Accessibility | [Android accessibility](https://developer.android.com/guide/topics/ui/accessibility); WCAG cross-ref | |
| Language floor | Sibling [`kotlin/REFERENCES.md`](../../languages/kotlin/REFERENCES.md) | |

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack architecture/Compose guidelines.
