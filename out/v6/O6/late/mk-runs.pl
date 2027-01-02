#!/usr/bin/perl
# mk-runs.pl PLANTS_DIR CANDIDATES EXCLUDE : writes PLANTS_DIR/NAME/RUN for every plant of lines.tsv:
# one line "program filter..." for each test program that has a test citing one of the plant's lines.
# The tests are those of the module `version_6` (CANDIDATES minus EXCLUDE). A STANDIN plant runs the
# barrier tests and the known bytes of `standin`; a CANARY plant runs every test of `version_6`.
my ($dir, $cand, $excl) = @ARGV;
my (%skip, %tests, %whole, %extra);
my $L = "$ENV{HOME}/projects/nanocrick-notes/out/v6/O6/late";
if (open(my $w, "<", "$L/whole.txt")) { while (<$w>) { chomp; $whole{$_} = 1; } }
if (open(my $x, "<", "$L/extra.tsv")) { while (<$x>) { chomp; my ($id, $prog, $t) = split /\t/; push @{$extra{$id}}, [$prog, $t]; } }
if (open(my $e, '<', $excl)) { while (<$e>) { chomp; my ($f, $t) = split /\t/; $skip{"$f\t$t"} = 1; } }
open(my $c, '<', $cand) or die;
while (<$c>) {
    chomp; my ($f, $t, $ids) = split /\t/; next if $skip{"$f\t$t"};
    my $prog = $f =~ m{^src/} ? 'nc_gym_card_oracle' : ($f =~ m{^tests/(\w+)\.rs$})[0];
    for my $id (split / /, $ids) { (my $short = $id) =~ s/^RULES-//; push @{$tests{$short}{$prog}}, "version_6::$t"; }
}
my %progs; for my $id (keys %tests) { $progs{$_} = 1 for keys %{$tests{$id}}; }
open(my $l, '<', "$dir/lines.tsv") or die;
while (<$l>) {
    chomp; my ($name, $ids) = split /\t/;
    next unless -d "$dir/$name";
    open(my $out, '>', "$dir/$name/RUN") or die;
    if ($ids eq 'CANARY') { print $out "$_ version_6::\n" for sort keys %progs; next; }
    if ($whole{$name}) { print $out "$_ version_6::\n" for grep { !/^standin/ } sort keys %progs; print $out "standin\nstandin_lines\n"; next; }
    my %run;
    for my $id (split /,/, $ids) {
        if ($id =~ /^STANDIN/) { $run{standin}{'barriers::'} = 1; $run{standin}{'s45_known_bytes'} = 1; next; }
        for my $prog (keys %{$tests{$id} || {}}) { $run{$prog}{$_} = 1 for @{$tests{$id}{$prog}}; }
        $run{$_->[0]}{$_->[1]} = 1 for @{$extra{$id} || []};
    }
    print $out "$_ " . join(' ', sort keys %{$run{$_}}) . "\n" for sort keys %run;
}
