# Renames the map project's words inside the string literals and comments of the Rust test files named; never an identifier.
use strict; my %w=(
 'rust/phases/src'=>'rust/stages/src','building_maps'=>'plan_tool','map-data'=>'plan-data','pool/hamlets'=>'stock/nooks','pool/legacy'=>'stock/old',
 'engine-key'=>'tool-key','engine_key'=>'tool_key','engine key'=>'tool key','drawing code'=>'shaping code','pool map'=>'stock plan','pool sheet'=>'stock sheet',
 'building-review'=>'sheet-review','building sheet'=>'plan sheet','size-audit'=>'scale-audit','map review'=>'plan review','the maps'=>'the plans',
 'settlement'=>'layout','glyph'=>'mark','hamlet'=>'nook','compound'=>'block','kuwabata'=>'millbrook','inashiro'=>'northford','ochiba'=>'eastlea',
 'shrine'=>'tower','village'=>'town','magistracy'=>'office');
my $re=join '|', map quotemeta, sort {length $b<=>length $a} keys %w; my $n=0;
sub r{my $t=shift; $t=~s/($re)/$n++;$w{$1}/ge; $t}
for my $f (@ARGV){ local $/; open my $h,'<',$f; my $s=<$h>; close $h;
 $s=~s{(//[^\n]*|r(\#+)".*?"\2|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])')}{r($1)}gse;
 open $h,'>',$f; print $h $s; close $h }
print "$n names\n";
