# Lab 06-02 — carp log
#
# WHY: Carp shows caller; structured logs need stable fields for grepping incidents.
# WORKED EXAMPLE: log_event JSON-ish line; confess_at for stack
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::CarpLog;
use strict;
use warnings;
use Carp qw(croak confess);
use Exporter 'import';
our @EXPORT_OK = qw(log_event require_positive);

sub log_event {
    my (%fields) = @_;
    $fields{level} //= 'info';
    $fields{ts} //= time;
    # stable key order for tests
    my @keys = sort keys %fields;
    return join(' ', map { "$_=$fields{$_}" } @keys);
}

sub require_positive {
    my ($n) = @_;
    croak "must be positive" unless defined $n && $n > 0;
    return $n;
}

1;
