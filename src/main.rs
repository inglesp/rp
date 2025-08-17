use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 4 {
        eprintln!("Usage: {} <find> <replace> <directory>", args[0]);
        std::process::exit(1);
    }
    
    let find_str = &args[1];
    let replace_str = &args[2];
    let directory = &args[3];
    
    match replace_in_directory(find_str, replace_str, directory) {
        Ok(count) => {
            println!("Replaced {} occurrences in {}", count, directory);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn replace_in_directory(find_str: &str, replace_str: &str, directory: &str) -> io::Result<usize> {
    let path = Path::new(directory);
    
    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Directory '{}' does not exist", directory)
        ));
    }
    
    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("'{}' is not a directory", directory)
        ));
    }
    
    let mut total_replacements = 0;
    visit_directory(path, find_str, replace_str, &mut total_replacements)?;
    Ok(total_replacements)
}

fn visit_directory(
    dir: &Path,
    find_str: &str,
    replace_str: &str,
    total_replacements: &mut usize,
) -> io::Result<()> {
    let entries = fs::read_dir(dir)?;
    
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_dir() {
            visit_directory(&path, find_str, replace_str, total_replacements)?;
        } else if path.is_file() {
            match replace_in_file(&path, find_str, replace_str) {
                Ok(count) => {
                    *total_replacements += count;
                    if count > 0 {
                        println!("Replaced {} occurrences in {}", count, path.display());
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to process {}: {}", path.display(), e);
                }
            }
        }
    }
    
    Ok(())
}

fn replace_in_file(file_path: &Path, find_str: &str, replace_str: &str) -> io::Result<usize> {
    let content = fs::read_to_string(file_path)?;
    let original_len = content.matches(find_str).count();
    
    if original_len == 0 {
        return Ok(0);
    }
    
    let new_content = content.replace(find_str, replace_str);
    fs::write(file_path, new_content)?;
    
    Ok(original_len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    
    struct TempDir {
        path: PathBuf,
    }
    
    impl TempDir {
        fn new() -> io::Result<Self> {
            let mut path = std::env::temp_dir();
            path.push(format!("rp_test_{}", std::process::id()));
            fs::create_dir_all(&path)?;
            Ok(TempDir { path })
        }
        
        fn path(&self) -> &Path {
            &self.path
        }
        
        fn create_file(&self, name: &str, content: &str) -> io::Result<PathBuf> {
            let file_path = self.path.join(name);
            fs::write(&file_path, content)?;
            Ok(file_path)
        }
        
        fn create_dir(&self, name: &str) -> io::Result<PathBuf> {
            let dir_path = self.path.join(name);
            fs::create_dir_all(&dir_path)?;
            Ok(dir_path)
        }
    }
    
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
    
    #[test]
    fn test_replace_in_file_with_matches() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        let file_path = temp_dir.create_file("test.txt", "hello world hello")?;
        
        let count = replace_in_file(&file_path, "hello", "hi")?;
        assert_eq!(count, 2);
        
        let content = fs::read_to_string(&file_path)?;
        assert_eq!(content, "hi world hi");
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_file_no_matches() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        let file_path = temp_dir.create_file("test.txt", "hello world")?;
        
        let count = replace_in_file(&file_path, "foo", "bar")?;
        assert_eq!(count, 0);
        
        let content = fs::read_to_string(&file_path)?;
        assert_eq!(content, "hello world");
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_file_empty_file() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        let file_path = temp_dir.create_file("empty.txt", "")?;
        
        let count = replace_in_file(&file_path, "hello", "hi")?;
        assert_eq!(count, 0);
        
        let content = fs::read_to_string(&file_path)?;
        assert_eq!(content, "");
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_file_nonexistent() {
        let result = replace_in_file(Path::new("/nonexistent/file.txt"), "hello", "hi");
        assert!(result.is_err());
    }
    
    #[test]
    fn test_replace_in_directory_single_file() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        temp_dir.create_file("test.txt", "hello world hello")?;
        
        let count = replace_in_directory("hello", "hi", temp_dir.path().to_str().unwrap())?;
        assert_eq!(count, 2);
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_directory_multiple_files() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        temp_dir.create_file("file1.txt", "hello world")?;
        temp_dir.create_file("file2.txt", "hello hello")?;
        temp_dir.create_file("file3.txt", "no match")?;
        
        let count = replace_in_directory("hello", "hi", temp_dir.path().to_str().unwrap())?;
        assert_eq!(count, 3);
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_directory_nested() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        temp_dir.create_file("root.txt", "hello")?;
        
        let sub_dir = temp_dir.create_dir("subdir")?;
        fs::write(sub_dir.join("nested.txt"), "hello hello")?;
        
        let sub_sub_dir = sub_dir.join("deeper");
        fs::create_dir_all(&sub_sub_dir)?;
        fs::write(sub_sub_dir.join("deep.txt"), "hello world hello")?;
        
        let count = replace_in_directory("hello", "hi", temp_dir.path().to_str().unwrap())?;
        assert_eq!(count, 5);
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_directory_nonexistent() {
        let result = replace_in_directory("hello", "hi", "/nonexistent/directory");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
    }
    
    #[test]
    fn test_replace_in_directory_not_a_directory() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        let file_path = temp_dir.create_file("not_a_dir.txt", "content")?;
        
        let result = replace_in_directory("hello", "hi", file_path.to_str().unwrap());
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidInput);
        
        Ok(())
    }
    
    #[test]
    fn test_replace_in_directory_empty_directory() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        
        let count = replace_in_directory("hello", "hi", temp_dir.path().to_str().unwrap())?;
        assert_eq!(count, 0);
        
        Ok(())
    }
    
    #[test]
    fn test_replace_with_empty_strings() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        temp_dir.create_file("test.txt", "hello world")?;
        
        let count = replace_in_directory("hello", "", temp_dir.path().to_str().unwrap())?;
        assert_eq!(count, 1);
        
        let content = fs::read_to_string(temp_dir.path().join("test.txt"))?;
        assert_eq!(content, " world");
        
        Ok(())
    }
    
    #[test]
    fn test_replace_empty_find_string() -> io::Result<()> {
        let temp_dir = TempDir::new()?;
        temp_dir.create_file("test.txt", "hello")?;
        
        // Empty find string should match between every character
        let count = replace_in_directory("", "x", temp_dir.path().to_str().unwrap())?;
        assert_eq!(count, 6); // Before 'h', 'e', 'l', 'l', 'o', and after 'o'
        
        Ok(())
    }
}
