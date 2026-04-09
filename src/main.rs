fn main(){
    let words = vec!["apple".to_string(), "first".to_string(), "rust".to_string()];

    for word in words {
        let pig_latin = convert_to_pig_latin(&word);
        println!("{} -> {}", word, pig_latin);
    }
}


fn convert_to_pig_latin(word : &str) -> String{
    let vowels = ['a', 'e', 'i', 'o', 'u'];

    //  * Get the first Character.
    //  * Using chars().next() is the safe way to handle UTF-8.

    let first_char = match word.chars().next(){
        Some(c) => c.to_ascii_lowercase(),
        None => return String::new(),
    };

    if vowels.contains(&first_char){
        // * Rule 1. Vowel Start.

        format!("{}-hay", word)
    }else{
        // * Rule 2. Consonant Start.
        //  * Rule 3. Take everything except for the first character.

        let suffix : String = word.chars().skip(1).collect();
        format!("{}- {}", suffix, first_char)
    }
}