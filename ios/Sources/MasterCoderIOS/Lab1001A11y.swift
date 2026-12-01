/// Lab 10-01 — A11y label builder
/// WHY: Empty labels fail VoiceOver audits and App Store a11y review.
/// WORKED EXAMPLE: button("Save", hint: "Persists") 
/// HARD MODE: Wipe; rebuild blind.
public struct A11yLabel: Equatable {
    public var label: String
    public var hint: String?
    public var traits: Set<String>
}

public func a11yButton(_ title: String, hint: String? = nil) -> A11yLabel {
    A11yLabel(label: title, hint: hint, traits: ["button"])
}

public func a11yImage(description: String) -> A11yLabel {
    A11yLabel(label: description, hint: nil, traits: ["image"])
}
