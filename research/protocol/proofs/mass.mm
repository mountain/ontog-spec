$( P0. Two-letter finite populations. A list is ordered and includes
   repetitions. Naturals are unary. The result type has two constructors.
   There are no axioms about a particular input population or its mass. $)
$c qseq qnil qA qB qnum qzero qsucc qresult qsame qdifferent $.
$c qcount qplus qtimes qcompare qorder qmass qtrace $.
$v qx qy qm qn qo qp qt qu qd $.
qvx $f qseq qx $.
qvy $f qseq qy $.
qvm $f qnum qm $.
qvn $f qnum qn $.
qvo $f qnum qo $.
qvp $f qnum qp $.
qvt $f qnum qt $.
qvu $f qnum qu $.
qvd $f qresult qd $.

q-empty $a qseq qnil $.
q-a $a qseq qA qx $.
q-b $a qseq qB qx $.
q-zero $a qnum qzero $.
q-succ $a qnum qsucc qm $.
q-same $a qresult qsame $.
q-different $a qresult qdifferent $.

$( count(list, number of As, length) $)
q-count-empty $a qcount qnil qzero qzero $.
${ q-count-tail $e qcount qx qm qn $.
   q-count-a $a qcount qA qx qsucc qm qsucc qn $.
   q-count-b $a qcount qB qx qm qsucc qn $.
$}

$( plus(m,n,o) and times(m,n,p) recurse on m. $)
q-add-zero $a qplus qzero qn qn $.
${ q-add-prev $e qplus qm qn qo $.
   q-add-succ $a qplus qsucc qm qn qsucc qo $.
$}
q-mul-zero $a qtimes qzero qn qzero $.
${ q-mul-prev $e qtimes qm qn qo $.
   q-mul-add $e qplus qn qo qp $.
   q-mul-succ $a qtimes qsucc qm qn qp $.
$}

$( Compare unary numbers by cancelling equal successors. $)
q-equal-zero $a qcompare qsame qzero qzero $.
q-more $a qcompare qdifferent qsucc qm qzero $.
q-less $a qcompare qdifferent qzero qsucc qn $.
${ q-cmp-prev $e qcompare qd qm qn $.
   q-cancel $a qcompare qd qsucc qm qsucc qn $.
$}

$( The two lengths are successors. Compare count(x)*len(y) and
   count(y)*len(x). For binary labels this decides equality of the
   uniform-on-positions output laws. $)
${ q-left $e qcount qx qm qsucc qn $.
   q-right $e qcount qy qo qsucc qp $.
   q-product-left $e qtimes qm qsucc qp qt $.
   q-product-right $e qtimes qo qsucc qn qu $.
   q-products $e qcompare qd qt qu $.
   q-by-mass $a qmass qd qx qy $.
$}

$( Compare lists as ordered labels, including the end of each list. $)
q-order-empty $a qorder qsame qnil qnil $.
q-order-a0 $a qorder qdifferent qA qx qnil $.
q-order-b0 $a qorder qdifferent qB qx qnil $.
q-order-0a $a qorder qdifferent qnil qA qy $.
q-order-0b $a qorder qdifferent qnil qB qy $.
q-order-ab $a qorder qdifferent qA qx qB qy $.
q-order-ba $a qorder qdifferent qB qx qA qy $.
${ q-order-tail $e qorder qd qx qy $.
   q-order-aa $a qorder qd qA qx qA qy $.
   q-order-bb $a qorder qd qB qx qB qy $.
$}
${ q-trace-left $e qcount qx qm qsucc qn $.
   q-trace-right $e qcount qy qo qsucc qp $.
   q-order-result $e qorder qd qx qy $.
   q-by-trace $a qtrace qd qx qy $.
$}
