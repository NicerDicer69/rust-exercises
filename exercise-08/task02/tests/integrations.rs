use task02::library::author::Author;
use task02::library::book::Book;
use task02::library::movie::Movie;

#[test]
fn book_von_aussen_erstellen_und_serialisieren() -> Result<(), serde_json::Error> {
    let author = Author::new("Edgar Allan Poe".to_string(), 1809);
    let book = Book::new("Der Rabe".to_string(), 2020, author);

    let json = serde_json::to_string(&book)?;

    assert!(json.contains("\"title\":\"Der Rabe\""));
    assert!(json.contains("\"birthYear\":1809"));   // camelCase-Umbenennung greift
    Ok(())
}

#[test]
fn movie_von_aussen_erstellen() -> Result<(), serde_json::Error> {
    let movie = Movie::new("The Day After Tomorrow".to_string(), 2004);
    let json = serde_json::to_string(&movie)?;
    assert!(json.contains("\"year\":2004"));
    Ok(())
}