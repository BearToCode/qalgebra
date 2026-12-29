/// Calls the macro `$implement` for each size of tuple, with its number of quantities, then a
/// type, a value and an index for each of them, as `2: A a 0, B b 1`.
macro_rules! for_each_tuple {
    ($implement:ident) => {
        for_each_tuple!(@sizes $implement []
            (1  A a 0 ) (2  B b 1 ) (3  C c 2 ) (4  D d 3 ) (5  E e 4 ) (6  F f 5 )
            (7  G g 6 ) (8  H h 7 ) (9  I i 8 ) (10 J j 9 ) (11 K k 10) (12 L l 11)
            (13 M m 12) (14 N n 13) (15 O o 14) (16 P p 15) (17 Q q 16) (18 R r 17)
            (19 S s 18) (20 T t 19) (21 U u 20) (22 V v 21) (23 W w 22) (24 X x 23)
            (25 Y y 24) (26 Z z 25)
        );
    };
    // Takes one more quantity into those taken so far, which make the next size
    (@sizes $implement:ident [$($taken:tt)*]
        ($n:literal $q:ident $value:ident $i:literal) $($rest:tt)*
    ) => {
        $implement!($n: $($taken)* $q $value $i);
        for_each_tuple!(@sizes $implement [$($taken)* $q $value $i,] $($rest)*);
    };
    (@sizes $implement:ident [$($taken:tt)*]) => {};
}
