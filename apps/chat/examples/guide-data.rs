//! Prints the text of every page in both languages, the chat pages included, for the documentation site.
fn main() {
    let extension = Some(&quirekit_chat_gallery::EXTENSION);
    println!("{:#}", quirekit_gallery::testing::guide_data(extension));
}
