# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Embedded

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-embedded-mindset` | [ISO/IEC 9899](https://www.iso.org/standard/74528.html) (C11/C17); industry MCU practice | Bare-metal constraints |
| `01-mmio-registers` | Vendor TRM / CMSIS (ARM); industry MMIO practice | Volatile register access |
| `02-gpio-abstraction` | Vendor GPIO chapters; industry HAL practice | Pin mux / direction |
| `03-interrupts` | ARM Architecture / NVIC (Cortex-M); industry ISR rules | Priority / nesting |
| `04-timers-systick` | ARMv7-M / ARMv8-M SysTick; vendor timer IP | Ticks and deadlines |
| `05-uart-serial` | EIA/TIA-232 (legacy RS-232); vendor UART | Async serial framing |
| `06-spi-i2c-sketch` | SPI: industry de facto; I²C: [NXP UM10204](https://www.nxp.com/docs/en/user-guide/UM10204.pdf) (I2C-bus spec) | Bus transactions |
| `07-dma-patterns` | Vendor DMA controller docs; industry practice | Descriptor / stream models |
| `08-rtos-basics` | FreeRTOS / Zephyr docs (industry); [POSIX.1](https://pubs.opengroup.org/onlinepubs/9699919799/) threads when hosted | Tasks / queues |
| `09-power-watchdog` | Vendor WDT / PMU; industry practice | Sleep + reset supervisors |
| `10-faults-debug` | ARM Fault Status; industry SWD/JTAG practice | HardFault triage |
| `11-boot-ota` | Industry practice (bootloaders / signed images); MCU vendor ROM boot | A/B OTA sketches |
| `12-drivers-architecture` | Industry practice (HAL vs LL drivers) | Layered drivers |
| `13-xp-testing` | Industry practice (host mocks / HIL) | Test doubles for MMIO |
| `14-production-issues` | Industry practice (brownout, EMI, ISR races) | Field failures |
| `15-security-safety` | [IEC 61508](https://www.iec.ch/functional-safety); MISRA C (industry); PSA Certified (industry) | Safety + secure boot concepts |
| `16-toolchain-delivery` | GNU Arm Embedded / LLVM; industry CI for firmware | Reproducible firmware builds |
| `17-clock-tree` | Vendor RCC / clock-control TRM | Mux, dividers, peripheral gates |
| `18-rtc-calendar` | Vendor RTC / calendar chapters | Counter, calendar, alarms |
| `19-reset-cause-catalog` | Vendor RCC / RCM reset-status | Sticky cause flags |
| `20-ground-return-emc-sketch` | Industry EMC / grounding practice (IPC, vendor HW notes) | Defensive design-review model only |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
