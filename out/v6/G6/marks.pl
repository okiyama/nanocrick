# marks.pl RED.TSV... : MARKS.txt from the red tests of plants.sh and plants.patch. A later file replaces a plant's rows of an earlier one.
use strict; my (%r,@order);
for my $f (@ARGV){ my %here; open my $h,'<',$f or die $f; while(<$h>){chomp; my @c=split /\t/; push @{$here{$c[0]}},[@c[1..3]]} $r{$_}=$here{$_} for keys %here }
my %p; open my $h,'<',"plants.patch" or die; while(<$h>){ next unless /^\+/; chomp; s/^\+\s*//; my $l=$_; for(/"(\d{3}[a-e]?|531-)"/g){ $p{$_}//=$l } $p{"531-"}//=$l if /531-/ }
$p{$_}="no value held: the pin is an empty text (logs/before-pins-world_gen.log)" for qw(473 474);
my %again=map{$_=>1} qw(017 052 075 101 111 123 137 140 149 217 227 232);
print "# G6, rules version 6 in the world: lines handed over as proved, each with the tests that go red under its plant (plants.sh, plants.patch).\n# id | program | proved again (a line that names no version) | reds | tests that go red (first four) | message of the first | plant\n";
for my $k (sort keys %r){ my $n=substr($k,0,3); my $id=$n eq '143'?'RULES-WIRE-143':$n eq '003'?'RULES-LIFE-003':"WORLD-$n"; my @t=@{$r{$k}}; my $last=$#t>3?3:$#t; my $m=$t[0][2]; $m=~s/\|/\//g;
 my $d=$p{$k}//$p{substr($k,0,4)}//'?'; $d=substr($d,0,170); $d=~s/\|/¦/g;
 print "$id | world | ".($again{$n}?'yes':'no')." | ".@t." | ".join(' ',map{$_->[1]}@t[0..$last])." | ".substr($m,0,140)." | $k: $d\n" }
