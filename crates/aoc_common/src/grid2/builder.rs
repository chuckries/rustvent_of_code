use crate::{Grid2, file_lines};

pub struct Grid2Builder<T> {
    _width: Option<usize>,
    _height: Option<usize>,
    _buffer: Vec<Vec<T>>,
}

impl<T> Grid2Builder<T> {
    pub fn from_file_as<F>(path: &str, f: F) -> Grid2<T> 
        where F: Fn(u8) -> T
    {
        let mut lines = file_lines(path).peekable();

        let first = lines.peek();
        if first.is_none() {
            panic!("empty file");
        }
        let first = first.unwrap();
        let width = first.len();
        if width == 0 {
            panic!("empty file")
        }

        // this might blow up, but assume a square-ish input
        let mut buffer: Vec<T> = Vec::with_capacity(width * width);
        let mut height = 0;

        for line in lines {
            if line.len() != width {
                panic!("jagged lines");
            }

            height += 1;
            buffer.extend(line.into_bytes().into_iter().map(&f));
        }

        buffer.shrink_to_fit();

        Grid2 {
            width,
            height,
            buffer
        }
    }

    pub fn from_2d_vec(vec: Vec<Vec<T>>) -> Grid2<T> {
        if vec.len() == 0 || vec[0].len() == 0 {
            panic!("empty grid");
        }

        let height = vec.len();
        let width = vec[0].len();

        let mut buffer = Vec::with_capacity(height * width);
        for row in vec {
            if row.len() != width {
                panic!("jagged input")
            }

            buffer.extend(row.into_iter());
        }

        Grid2 {
            width,
            height,
            buffer
        }
    }
}

impl Grid2Builder<u8> {
    pub fn from_file(path: &str) -> Grid2<u8> {
        Self::from_file_as(path, |c| c)
    }
}