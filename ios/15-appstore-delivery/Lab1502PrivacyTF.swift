/// Lab 15-02 — Privacy nutrition + TestFlight stage model
/// WHY: App Privacy labels and TF groups are release data, not afterthoughts.
/// WORKED EXAMPLE: declare purpose; stage .external.
/// HARD MODE: Wipe; rebuild blind.
public struct DataTypeUse: Equatable {
    public var dataType: String
    public var purpose: String
    public var linkedToIdentity: Bool
    public init(dataType: String, purpose: String, linkedToIdentity: Bool) {
        self.dataType = dataType
        self.purpose = purpose
        self.linkedToIdentity = linkedToIdentity
    }
}

public enum TestFlightStage: String, Equatable {
    case internalTesting, externalTesting, appStore
}

public struct ReleaseMeta: Equatable {
    public var privacy: [DataTypeUse]
    public var stage: TestFlightStage
    public init(privacy: [DataTypeUse], stage: TestFlightStage) {
        self.privacy = privacy
        self.stage = stage
    }
    public var collectsLocation: Bool {
        privacy.contains { $0.dataType == "location" }
    }
}
