# Lab 08-01 — dip ports
#
# WHY: Depend on ports (coderefs/roles), not concrete IO — tests inject fakes.
# WORKED EXAMPLE: TransferService uses LedgerPort; InMemoryLedger for tests
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::LedgerPort;
# duck-typed: credit($acct,$amt), balance($acct)

package Lab::InMemoryLedger;
use strict;
use warnings;
sub new { bless { bal => {} }, $_[0] }
sub credit {
    my ($self, $acct, $amt) = @_;
    $self->{bal}{$acct} += $amt;
}
sub balance { $_[0]->{bal}{$_[1]} // 0 }

package Lab::TransferService;
use strict;
use warnings;
sub new {
    my ($class, $ledger) = @_;
    die "ledger required" unless $ledger;
    bless { ledger => $ledger }, $class;
}
sub transfer {
    my ($self, $from, $to, $amt) = @_;
    die "amount" unless $amt > 0;
    die "insufficient" if $self->{ledger}->balance($from) < $amt;
    $self->{ledger}->credit($from, -$amt);
    $self->{ledger}->credit($to, $amt);
    return 1;
}

1;
