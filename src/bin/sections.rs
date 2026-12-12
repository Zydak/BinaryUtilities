use bin_utils::pe;

fn main() {
    let sections = pe::section_scanner::get_text_section(None).unwrap();

    for section in sections {
        println!("{}", section.name);
    }
}
