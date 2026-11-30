# Lab 06-01 — eval try
#
# WHY: Raw eval leaks $@; localize and rethrow with context for production diagnosis.
# WORKED EXAMPLE: try_run returns [ok, value|error]; wrap_error chains message
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::EvalTry;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(try_run wrap_error);

# Returns { ok => 1, value => $v } or { ok => 0, error => $@ }
sub try_run {
    my ($code) = @_;
    local $@;
    my $value = eval { $code->() };
    if ($@) {
        return { ok => 0, error => $@ };
    }
    return { ok => 1, value => $value };
}

sub wrap_error {
    my ($msg, $code) = @_;
    local $@;
    my $value = eval { $code->() };
    if (my $err = $@) {
        chomp $err;
        die "$msg: $err\n";
    }
    return $value;
}

1;
