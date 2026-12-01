# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Wireless

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-rf-mindset` | ITU / national RF regs (e.g. FCC); industry link-budget practice | Not a single RFC |
| `01-nfc-iso14443-sketch` | [ISO/IEC 14443](https://www.iso.org/standard/73599.html) (Proximity cards / NFC Type A/B) | Paywalled ISO; cite by number |
| `02-nfc-secure-element-sketch` | [ISO/IEC 7816](https://www.iso.org/standard/54089.html) (smart cards); GlobalPlatform Card Spec (industry) | APDU / SE channel concepts |
| `03-ble-gap-gatt` | [Bluetooth Core Specification](https://www.bluetooth.com/specifications/specs/) (GAP/GATT) | Bluetooth SIG; not IETF |
| `04-ble-pairing-bonding-sketch` | Bluetooth Core Spec — Security Manager (SM) | Pairing/bonding procedures |
| `05-wifi-80211-frames` | [IEEE 802.11](https://standards.ieee.org/ieee/802.11/) (WLAN MAC/PHY) | Management/data frame headers |
| `06-wifi-assoc-roam-sketch` | IEEE 802.11 (association / roaming procedures) | State machines in 802.11 |
| `07-coexistence-interference` | [IEEE 802.15.2](https://standards.ieee.org/ieee/802.15.2/) (coexistence); industry RF practice | 2.4 GHz coexistence notes |
| `08-power-latency-tradeoffs` | Industry practice; BLE/Wi-Fi power-save parameters in SIG/IEEE docs | Duty cycle vs latency |
| `09-security-threats` | IEEE 802.11i / WPA2–WPA3 (Wi-Fi Alliance); Bluetooth LE Secure Connections | Defensive threat awareness |
| `10-architecture-hal` | Industry practice (HAL / portability layers) | No single RFC |
| `11-xp-testing` | Industry practice (golden PDU / RF-free sims) | Host-runnable fixtures |
| `12-production-issues` | Industry practice (retries, duty-cycle bugs) | Field failure modes |
| `13-toolchain-delivery` | Industry practice (firmware signing / release) | See also wireless security specs above |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
