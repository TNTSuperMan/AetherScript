fn main<
    A,
    B: Display,
    C: Deref<smi>,
    D: PromiseLike<float, B>,
>(
    a: bigint,
    mut b: str,
    c: mut [C],
    d: bool
): unique {
    print("Hello, World!");
    if !c.is_empty() {
        print(0n);
        print(10n);
    }
    while c[0] == 5 {
        c[0] = 3.14;
        c &&= c.next(~1 > 0);
        c.next += todo() && a;
    }
    c[0]
}
