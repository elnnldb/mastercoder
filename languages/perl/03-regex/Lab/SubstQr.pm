# Lab 03-02 — subst qr
#
# WHY: qr// compiles once; /x keeps production regexes readable and reviewable.
# WORKED EXAMPLE: redact_secrets; compile_word_re matches whole words
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::SubstQr;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(redact_secrets compile_word_re);

my $SECRET_RE = qr/
    (?:password|token|api[_-]?key)
    \s* [=:] \s*
    \S+
/xi;

sub redact_secrets {
    my ($text) = @_;
    $text =~ s/$SECRET_RE/[REDACTED]/g;
    return $text;
}

sub compile_word_re {
    my ($word) = @_;
    return qr/\b\Q$word\E\b/i;
}

1;
