# Lab 10-02 — fake mailer
#
# WHY: Fakes beat mocks for readable XP tests; assert on recorded interactions.
# WORKED EXAMPLE: Notifier uses MailerPort; FakeMailer records sends
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::FakeMailer;
use strict;
use warnings;
sub new { bless { sent => [] }, $_[0] }
sub send {
    my ($self, %msg) = @_;
    push @{ $self->{sent} }, \%msg;
    return 1;
}
sub sent { $_[0]->{sent} }

package Lab::Notifier;
use strict;
use warnings;
sub new {
    my ($class, $mailer) = @_;
    bless { mailer => $mailer }, $class;
}
sub welcome {
    my ($self, $email) = @_;
    return $self->{mailer}->send(to => $email, subject => 'Welcome', body => 'Hi');
}

1;
