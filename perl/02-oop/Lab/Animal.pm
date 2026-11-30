# Lab 02-02 — inherit compose
#
# WHY: Prefer composition for behavior injection; inheritance for is-a with care.
# WORKED EXAMPLE: Dog isa Animal; Logger injected into Service
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::Animal;
use strict;
use warnings;
sub new { bless { name => $_[1] }, $_[0] }
sub speak { '...' }
sub name { $_[0]->{name} }

package Lab::Dog;
use strict;
use warnings;
use parent -norequire, 'Lab::Animal';
sub speak { 'woof' }

package Lab::Service;
use strict;
use warnings;
sub new {
    my ($class, %args) = @_;
    die "logger required" unless $args{logger};
    bless { logger => $args{logger}, calls => 0 }, $class;
}
sub run {
    my ($self, $msg) = @_;
    $self->{calls}++;
    $self->{logger}->($msg);
    return $self->{calls};
}

1;
