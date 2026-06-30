pub fn factors(n: u64) -> Vec<u64> {
    let mut primes_factors: Vec<u64> = Vec::new();
    let mut num: u64 = n;
    let mut factor: u64 = 2;

    while num > 1 {
        while num % factor == 0 {
            primes_factors.push(factor);
            num /= factor;
        }
        factor += 1;
    }

    primes_factors
}
