
extern "C" fn step_c(value: u64) -> u64 {
    value.wrapping_mul(1_664_525).wrapping_add(1_013_904_223)
}


extern "C" fn step_cpp(value: u64) -> u64 {
    value.wrapping_mul(1_103_515_245).wrapping_add(12_345)
}


extern "C" fn step_rust(value: u64) -> u64 {
    value.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1)
}

fn main() {
    let mut round = 0_u64;
    let mut state = 17_u64;

    while round < 200_000_000 {
        state = step_c(state);
        state = step_cpp(state);
        state = step_rust(state);
        round += 1;
    }

    println!("{state}");
}
