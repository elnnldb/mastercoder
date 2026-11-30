# Lab 05-01 — exporter
#
# WHY: Export only intentional symbols; @EXPORT_OK beats dumping everything into callers.
# WORKED EXAMPLE: MathKit::add/mul via EXPORT_OK; nothing exported by default
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::MathKit;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT = ();              # nothing by default
our @EXPORT_OK = qw(add mul);
our %EXPORT_TAGS = ( all => [@EXPORT_OK] );

sub add { $_[0] + $_[1] }
sub mul { $_[0] * $_[1] }
sub _secret { 'nope' }         # never export

1;
