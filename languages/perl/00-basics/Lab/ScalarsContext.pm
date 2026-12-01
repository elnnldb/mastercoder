# Lab 00-01 — scalars context
#
# WHY: Scalar context vs list context silently changes return values and bugs production parsers.
# WORKED EXAMPLE: defined_or(undef,'x')='x'; len_or_zero(undef)=0; first_or(undef,1,2)=1
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::ScalarsContext;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(defined_or len_or_zero first_or);

# // is defined-or: only replaces undef, not empty string
sub defined_or {
    my ($val, $default) = @_;
    return defined $val ? $val : $default;
}

# Force scalar context on @_ length
sub len_or_zero {
    my ($s) = @_;
    return defined $s ? length($s) : 0;
}

# First defined value among args
sub first_or {
    for my $v (@_) {
        return $v if defined $v;
    }
    return;
}

1;
