$( F0. A fixed equational theory of finite forms. Variables range over forms.
   All terms are prefix. In particular cross blank denotes a mark.
   The loader must pin this file before accepting a generated suffix. $)
$c form eq blank beside cross $.
$v a b c d e f g h i j k l m n o p q r s t u v w x y z $.
va $f form a $.
vb $f form b $.
vc $f form c $.
vd $f form d $.
ve $f form e $.
vf $f form f $.
vg $f form g $.
vh $f form h $.
vi $f form i $.
vj $f form j $.
vk $f form k $.
vl $f form l $.
vm $f form m $.
vn $f form n $.
vo $f form o $.
vp $f form p $.
vq $f form q $.
vr $f form r $.
vs $f form s $.
vt $f form t $.
vu $f form u $.
vv $f form v $.
vw $f form w $.
vx $f form x $.
vy $f form y $.
vz $f form z $.

nil $a form blank $.
mark $a form cross a $.
join $a form beside a b $.

$( Equational reasoning and congruence. Uniform substitution is native. $)
id $a eq a a $.
${ hsym $e eq a b $. sym $a eq b a $. $}
${ ht1 $e eq a b $. ht2 $e eq b c $. trans $a eq a c $. $}
${ hx $e eq a b $. under $a eq cross a cross b $. $}
${ hj1 $e eq a b $. hj2 $e eq c d $. both $a eq beside a c beside b d $. $}

$( Write unordered juxtaposition as a binary tree with a blank unit. $)
unit $a eq beside a blank a $.
swap $a eq beside a b beside b a $.
assoc $a eq beside beside a b c beside a beside b c $.

$( The two initials. The consequences, including iteration, follow as proved statements. $)
J1 $a eq cross beside cross a a blank $.
J2 $a eq cross beside cross beside a c cross beside b c beside cross beside cross a cross b c $.
left-unit $p eq beside blank a a $= nil va join va nil join va nil va swap va unit trans $.
reflect $p eq cross cross a a $= va mark mark nil va join va va mark mark va mark mark mark va mark mark join mark va join nil va join va mark mark va mark mark va join mark va mark va join mark join mark va mark mark mark va mark mark join mark va join va mark mark va mark mark va join mark nil join mark va mark mark va join mark va mark va join mark join mark va mark mark va mark mark va join mark mark va mark mark va join mark nil join mark va mark mark va va mark mark join mark mark va mark mark va join mark mark va mark mark nil va va mark mark join mark join mark va va mark mark join mark mark va mark mark va mark va mark mark join mark va va mark mark join mark join mark nil va va mark mark join mark join mark va mark mark va mark mark va mark join mark va mark mark join va mark va mark mark join mark va va mark mark join mark join mark va mark mark nil va mark mark join va mark mark va mark join mark va mark mark join nil va mark mark join va mark mark va mark mark left-unit sym nil va mark mark va mark join mark va mark mark va mark mark va mark mark va mark join mark nil va mark J1 sym va mark mark id both trans va mark va mark mark join mark va va mark mark join mark join mark va mark mark va mark join mark va mark mark join va mark va va mark mark J2 sym trans va mark va mark mark join mark va va mark mark join mark join nil va va mark mark join mark join va mark va mark mark join mark nil va va mark mark join mark va va mark mark join mark va mark va mark mark join mark va mark mark va mark join mark nil va mark va mark mark join va mark mark va mark join va mark va mark mark swap under va mark J1 trans va va mark mark join mark id both under trans nil va va mark mark join mark join va va mark mark join mark va va mark mark join mark left-unit under trans va va mark mark join mark va mark mark va join mark va va mark mark join va mark mark va join va va mark mark swap under under trans va mark mark va join mark va mark mark va join mark nil join va mark mark va join mark nil join va mark mark va join mark va mark mark va join mark unit sym under trans va mark mark va join mark nil join va mark mark va join mark va mark va join mark join va mark mark va join mark va mark mark va join mark nil va mark va join mark va mark mark va join mark id va mark va join mark nil va J1 sym both under trans va mark mark va mark va J2 trans va mark mark mark va mark mark join mark nil va va va mark mark J1 va id both trans va left-unit trans $.
generate $p eq beside cross beside a b b beside cross a b $= va vb join mark vb join va mark vb join mark mark va mark vb join va vb join mark vb join va mark vb join mark nil join mark va mark vb join mark mark va vb join mark vb join va mark vb join mark vb mark vb join mark join mark va mark vb join mark nil join mark va vb join mark vb join va mark mark vb mark mark join mark vb join va mark vb join mark vb mark vb join mark join mark va vb join mark va mark mark vb mark mark join mark vb vb va vb join va mark mark vb mark mark join va va mark mark vb vb mark mark va mark mark va va reflect sym vb mark mark vb vb reflect sym both under vb id both va mark vb join mark vb mark vb join mark join mark va mark mark vb mark mark join mark vb join va mark vb mark vb J2 sym trans va mark vb join mark vb mark vb join mark join va mark vb join mark nil join va mark vb join mark va mark vb join mark vb mark vb join mark nil va mark vb join mark id vb J1 both under trans va mark vb join mark nil join va mark vb join mark va mark vb join mark unit under trans va mark vb join reflect trans $.
position-open $p eq beside cross a a cross blank $= va mark va join va mark va join mark mark nil mark va mark va join mark mark va mark va join va mark va join reflect sym va mark va join mark nil va J1 under trans $.
integrate $p eq beside cross blank a cross blank $= nil mark va join va mark va join nil mark va mark va join nil mark va join va mark va join nil va join mark va join nil mark va join va mark nil va join mark va va va nil va join nil va join va va left-unit sym under va id both nil va generate trans sym va position-open trans $.
right-top $p eq beside a cross blank cross blank $= va nil mark join nil mark va join nil mark va nil mark swap va integrate trans $.
iterate $p eq beside a a a $= va va join nil va join va va va join va mark va join mark va join nil va join va va join va mark mark va join va mark va join mark va join va va mark mark va va va mark mark va va reflect sym va id both va mark va join mark va join va mark mark va join va mark va generate sym trans va mark va join mark nil va va va J1 va id both trans va left-unit trans $.
calling $p eq beside cross blank cross blank cross blank $= nil mark integrate $.
crossing $p eq cross cross blank blank $= nil reflect $.
take-blank $p eq beside a a beside blank a $= va va join va nil va join va iterate nil va join va va left-unit sym trans $.
take-mark $p eq beside a cross a beside cross blank cross a $= va va mark join nil mark nil mark va mark join va va mark join va mark va join nil mark va va mark swap va position-open trans nil mark va mark join nil mark va mark integrate sym trans $.
${
  hc $e eq beside a c beside b c $.
guard-mark $p eq beside cross a c beside cross b c $= va mark vc join vb vc join mark vc join vb mark vc join va mark vc join va vc join mark vc join vb vc join mark vc join va vc join mark vc join va mark vc join va vc generate sym va vc join mark vb vc join mark vc vc va vc join vb vc join hc under vc id both trans vb vc generate trans $.
$}
${
  hp $e eq beside a e beside b e $.
  hq $e eq beside c e beside d e $.
guard-join $p eq beside beside a c e beside beside b d e $= va vc join ve join vb vd ve join join vb vd join ve join va vc join ve join vb vc ve join join vb vd ve join join va vc join ve join vb vc join ve join vb vc ve join join va vc join ve join vb ve join vc join vb vc join ve join va vc join ve join va ve join vc join vb ve join vc join va vc join ve join va ve vc join join va ve join vc join va vc join ve join va vc ve join join va ve vc join join va vc ve assoc va va vc ve join ve vc join va id vc ve swap both trans va ve join vc join va ve vc join join va ve vc assoc sym trans va ve join vb ve join vc vc hp vc id both trans vb ve join vc join vb vc ve join join vb vc join ve join vb ve join vc join vb ve vc join join vb vc ve join join vb ve vc assoc vb vb ve vc join vc ve join vb id ve vc swap both trans vb vc join ve join vb vc ve join join vb vc ve assoc sym trans trans vb vc ve assoc trans vb vb vc ve join vd ve join vb id hq both trans vb vd join ve join vb vd ve join join vb vd ve assoc sym trans $.
$}
${
  hl $e eq beside a c beside b c $.
  hr $e eq beside a cross c beside b cross c $.
cases $p eq a b $= va vb vc join mark vb vc mark join mark join mark vb va va vc join mark va vc mark join mark join mark vb vc join mark vb vc mark join mark join mark va vc join mark va vc mark join mark join mark va va vc join mark va vc mark join mark join mark nil va join va va vc join mark va vc mark join mark join mark vc mark mark vc mark join mark va join nil va join va vc join mark va vc mark join mark join mark vc mark vc mark mark join mark va join vc mark mark vc mark join mark va join va vc join mark va vc mark join mark join mark vc va join mark vc mark va join mark join mark vc mark vc mark mark join mark va join va vc join mark va vc mark join mark join vc va join mark vc mark va join mark join va vc join mark vc va join mark va vc mark join mark vc mark va join mark va vc join vc va join va vc swap under va vc mark join vc mark va join va vc mark swap under both under vc vc mark va J2 trans vc mark vc mark mark join mark vc mark mark vc mark join mark va va vc mark vc mark mark join vc mark mark vc mark join vc mark vc mark mark swap under va id both trans vc mark mark vc mark join mark nil va va vc mark J1 va id both trans va left-unit trans sym va vc join mark va vc mark join mark join vb vc join mark vb vc mark join mark join va vc join mark vb vc join mark va vc mark join mark vb vc mark join mark va vc join vb vc join hl under va vc mark join vb vc mark join hr under both under trans vb vc join mark vb vc mark join mark join mark nil vb join vb vb vc join mark vb vc mark join mark join mark vc mark mark vc mark join mark vb join nil vb join vb vc join mark vb vc mark join mark join mark vc mark vc mark mark join mark vb join vc mark mark vc mark join mark vb join vb vc join mark vb vc mark join mark join mark vc vb join mark vc mark vb join mark join mark vc mark vc mark mark join mark vb join vb vc join mark vb vc mark join mark join vc vb join mark vc mark vb join mark join vb vc join mark vc vb join mark vb vc mark join mark vc mark vb join mark vb vc join vc vb join vb vc swap under vb vc mark join vc mark vb join vb vc mark swap under both under vc vc mark vb J2 trans vc mark vc mark mark join mark vc mark mark vc mark join mark vb vb vc mark vc mark mark join vc mark mark vc mark join vc mark vc mark mark swap under vb id both trans vc mark mark vc mark join mark nil vb vb vc mark J1 vb id both trans vb left-unit trans trans $.
$}
