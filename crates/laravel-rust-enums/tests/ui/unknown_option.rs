#[derive(Clone, Copy, laravel_enums::Cases, laravel_enums::Translatable)]
#[enums(prefix = "x")]
enum Status {
    Active,
}

fn main() {}
