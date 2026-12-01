# Perl — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| Track-wide policy | [perlpolicy](https://perldoc.perl.org/perlpolicy) | Compatibility, deprecation, security fix policy |
| 00–06 Language | [perldoc](https://perldoc.perl.org/) — `perlsyn`, `perldata`, `perlop`, `perlsub`, `perlref` | Living documentation = language standard surface |
| 02 OOP | `perlobj`, `perlootut`; modern: [Corinna / class feature](https://perldoc.perl.org/perlclass) (5.38+) | |
| 03 Regex | `perlre`, `perlretut`; Unicode via `perlunicode` | Closely tied to Unicode Regular Expressions UTS #18 concepts |
| 05 Modules | `perlmod`, `perlmodlib`; [PAUSE](https://pause.perl.org/) | Package / namespace rules |
| 07 Processes | `perlipc`, `perlthrtut` | IPC / threads (interpreter threads caveats) |
| 10 Testing | [Test::More](https://metacpan.org/pod/Test::More); TAP ([Test Anything Protocol](http://testanything.org/)) | De-facto test interchange |
| 12 CPAN toolchain | [CPAN](https://www.cpan.org/); [MetaCPAN](https://metacpan.org/); ExtUtils / Module::Build ecosystem | Distribution norms |
| 13 Security | `perlsec` (taint mode); perlpolicy security | Taint is a first-class safety feature |
| 14 Delivery | [CPAN distribution docs](https://pause.perl.org/); [SemVer](https://semver.org/) when adopted | VERSION discipline |
| Unicode | [Unicode Standard](https://www.unicode.org/standard/standard.html); `perlunicode` | |

**PRIMARY:** [perlpolicy](https://perldoc.perl.org/perlpolicy) + core [perldoc](https://perldoc.perl.org/) language pages.
