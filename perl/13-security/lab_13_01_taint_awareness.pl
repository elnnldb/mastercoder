# Lab 13-01 — taint awareness
#
# WHY: Tainted input must be validated before use in open/system — laundering is deliberate.
# WORKED EXAMPLE: untaint_path allows [\w./-]+ only; reject shell metacharacters
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::TaintAwareness;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(untaint_path is_safe_token);

sub is_safe_token {
    my ($s) = @_;
    return defined $s && $s =~ /\A[A-Za-z0-9_-]+\z/;
}

# Simulate untaint: only return if pattern fully matches
sub untaint_path {
    my ($s) = @_;
    return unless defined $s;
    if ($s =~ /\A([\w.\/-]+)\z/) {
        my $clean = $1;
        return if $clean =~ /\.\./;  # no traversal
        return $clean;
    }
    return;
}

1;
