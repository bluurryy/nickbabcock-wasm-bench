use wasm_bindgen::prelude::*;

type Bump = bump_scope::Bump<bump_scope::alloc::Global, 1, false, true, false>;

#[wasm_bindgen]
pub fn bump_allocation(corpus: &str, iterations: usize) -> usize {
    let capacity = (std::mem::size_of::<&str>() * corpus.len() * iterations * 5)
        + (std::mem::size_of::<Vec<&str>>() * iterations)
        + std::mem::size_of::<Vec<Vec<&str>>>();

    let bump = Bump::with_capacity(std::alloc::Layout::array::<u8>(capacity).unwrap());

    let mut data = bump_scope::BumpVec::new_in(&bump);
    for _ in 0..iterations {
        let mut new_data = bump_scope::BumpVec::with_capacity_in(5, &bump);
        for _ in 0..5 {
            new_data.push(bump.alloc_str(corpus));
        }
        data.push(new_data);
    }
    data.len()
}
