$( P0. A wire value has one object and a spelling witness.
   pstd is canonical. palt represents a distinct noncanonical spelling.
   The statements concern this abstract representation, not a Rust parser. $)
$c pvalue pspell pterm pobj pwire pnote pstd palt pread pforget pwrite prestore peval peq papart $.
$v pX pY pZ pL pR pV $.
px $f pvalue pX $.
py $f pspell pY $.
pz $f pspell pZ $.
pl $f pterm pL $.
pr $f pterm pR $.
pv $f pterm pV $.

p-std $a pspell pstd $.
p-alt $a pspell palt $.
p-obj $a pterm pobj pX $.
p-wire $a pterm pwire pX pY $.
p-note $a pterm pnote pX pY $.
p-read $a pterm pread pL $.
p-forget $a pterm pforget pL $.
p-write $a pterm pwrite pL $.
p-restore $a pterm prestore pL $.

p-input-wire $a peval pwire pX pY pwire pX pY $.
p-input-object $a peval pobj pX pobj pX $.
${ ph-read $e peval pL pwire pX pY $.
   p-ev-read $a peval pread pL pnote pX pY $. $}
${ ph-forget $e peval pL pnote pX pY $.
   p-ev-forget $a peval pforget pL pobj pX $. $}
${ ph-write $e peval pL pobj pX $.
   p-ev-write $a peval pwrite pL pwire pX pstd $. $}
${ ph-restore $e peval pL pnote pX pY $.
   p-ev-restore $a peval prestore pL pwire pX pY $. $}

${ ph-left $e peval pL pV $. ph-right $e peval pR pV $.
   p-same $a peq pL pR $. $}
${ ph-std $e peval pL pwire pX pstd $. ph-alt $e peval pR pwire pX palt $.
   p-separate $a papart pL pR $. $}
${ ph-invert $e papart pL pR $. p-swap $a papart pR pL $. $}
