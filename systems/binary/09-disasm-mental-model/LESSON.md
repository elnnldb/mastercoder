# 09 — Disasm mental model

Debuggers and crash symbolizers are only as honest as the decoder under them. If opcode/field boundaries are wrong, you “fix” a jump that was never there — and production postmortems chase ghosts. A tiny ISA makes the decode → format pipeline obvious before you trust Capstone output.

## Mental model

Bytes → structured instruction (opcode + operands) → text. Formatters never invent fields the decoder did not produce.

## Diagram

```text
  Stream:  [B0][B1][B2]…
              │
              ▼
         decode(word):
           opcode = bits [15:11]   (example toy layout)
           rd/rs/imm = remaining fields
              │
              ▼
         insn_t { op, rd, rs, imm }
              │
              ▼
         format → "ADD r1, r2, #4"

  Bad decode: wrong field widths → plausible-looking lies in the listing
```

## Labs

- `09-01` — Toy ISA decode (`lab_09_01_toy_isa_decode.c`)
- `09-02` — Disasm text from decoded insn (`lab_09_02_toy_disasm_text.c`)

```bash
make lab ID=09-01
```

Decode first; only then stringify. Unknown opcodes should be explicit, not silent NOPs.

## Common mistakes

Formatting before validating opcode; sign-extending immediates inconsistently between decode and print; advancing the PC by the wrong size; treating host endianness as instruction endianness without a rule.

## Checkpoint

1. Where does the toy opcode field live (bit range) relative to the word?
2. Why should formatters sit on decode results rather than re-parsing bytes?
3. What should happen on an unknown opcode in a defensive disassembler?
4. How does a wrong immediate width change both execution *and* the printed listing?
5. Why practice on a toy ISA before vendor manuals (Intel SDM / ARM ARM)?

## Standards

- **PRIMARY:** CPU vendor ISA manuals (Intel SDM / ARM ARM)
- See also track [REFERENCES.md](../REFERENCES.md)
