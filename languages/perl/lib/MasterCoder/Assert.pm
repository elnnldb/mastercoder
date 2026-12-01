package MasterCoder::Assert;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(eq_ok is_true is_false dies_ok);

sub eq_ok {
    my ($got, $want, $name) = @_;
    $name //= 'eq';
    if (!defined $got && !defined $want) { return 1 }
    if (defined $got && defined $want && "$got" eq "$want") { return 1 }
    die "Assert failed ($name): got=@{[defined $got ? $got : 'undef']} want=@{[defined $want ? $want : 'undef']}\n";
}

sub is_true  { $_[0] or die "Assert true failed: $_[1]\n"; 1 }
sub is_false { !$_[0] or die "Assert false failed: $_[1]\n"; 1 }

sub dies_ok {
    my ($code, $name) = @_;
    $name //= 'dies';
    my $ok = eval { $code->(); 0 };
    return 1 if !defined $ok && $@;
    die "Assert dies_ok failed ($name)\n";
}

1;
