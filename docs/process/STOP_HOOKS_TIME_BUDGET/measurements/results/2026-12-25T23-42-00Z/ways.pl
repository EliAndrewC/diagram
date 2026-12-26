# each way has its own file, the order is drawn anew each round, each step is timed; ms
use strict; use Time::HiRes 'time'; use List::Util 'shuffle';
my($dir,$n,$size,$gap)=@ARGV; my $t="x"x$size; my %r; my $w;
sub part{my($p,$f)=@_;my $s=time;$f->();push @{$r{"$w $p"}},1000*(time-$s)}
sub w{my($f,$m)=@_; open my $h,$m,$f or die "$f $!"; print $h $t; close $h or die}
my %way=(
 rename=>sub{part(write=>sub{w("$dir/r.n",">")});part(rename=>sub{rename "$dir/r.n","$dir/r" or die})},
 exchange=>sub{part(write=>sub{w("$dir/e.n",">")});part(swap=>sub{my($a,$b)=("$dir/e.n","$dir/e");syscall(316,-100,$a,-100,$b,2)==0 or die $!});part(unlink=>sub{unlink "$dir/e.n"})},
 truncate=>sub{w("$dir/t",">")}, inplace=>sub{w("$dir/i","+<")});
w("$dir/$_",">") for qw(r e t i); 
for(1..$n){for my $k (shuffle keys %way){select undef,undef,undef,$gap;$w=$k;my $s=time;$way{$k}->();push @{$r{$k}},1000*(time-$s)}}
for my $k (sort keys %r){my @s=sort{$a<=>$b}@{$r{$k}};my $sum=0;$sum+=$_ for @s;printf "%6d bytes %-16s n=%d mean %.2f median %.2f p90 %.2f p99 %.1f max %.1f\n",$size,$k,$n,$sum/$n,$s[$n/2],$s[$n*0.9],$s[$n*0.99],$s[-1]}
