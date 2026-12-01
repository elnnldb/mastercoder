# Lab 11-01 — retry backoff
#
# WHY: Unbounded retries amplify outages; budget + backoff contains blast radius.
# WORKED EXAMPLE: retry_with(attempts, sleep_fn) succeeds on 3rd try
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::RetryBackoff;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(retry_with);

sub retry_with {
    my (%args) = @_;
    my $attempts = $args{attempts} // 3;
    my $code = $args{code} or die "code";
    my $sleep = $args{sleep} // sub { };
    my $last_err;
    for my $i (1 .. $attempts) {
        local $@;
        my $v = eval { $code->($i) };
        return $v unless $@;
        $last_err = $@;
        $sleep->($i) if $i < $attempts;
    }
    die $last_err;
}

1;
