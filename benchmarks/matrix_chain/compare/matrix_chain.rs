struct Matrix {
    size: i64,
    cells: Vec<Vec<i64>>,
}

fn blank(count: i64) -> Matrix {
    let mut result = Matrix {
        size: count,
        cells: Vec::new(),
    };
    let mut row = 0;
    while row < count {
        let mut line = Vec::new();
        let mut column = 0;
        while column < count {
            line.push(0);
            column += 1;
        }
        result.cells.push(line);
        row += 1;
    }
    result
}

fn filled(count: i64, scale: i64, offset: i64) -> Matrix {
    let mut result = blank(count);
    let mut row = 0;
    while row < count {
        let mut column = 0;
        while column < count {
            result.cells[row as usize][column as usize] = (row * scale + column * offset) % 100;
            column += 1;
        }
        row += 1;
    }
    result
}

fn multiplied(left: &Matrix, right: &Matrix) -> Matrix {
    let mut result = blank(left.size);
    let mut row = 0;
    while row < left.size {
        let mut column = 0;
        while column < right.size {
            let mut total = 0;
            let mut step = 0;
            while step < left.size {
                total += left.cells[row as usize][step as usize]
                    * right.cells[step as usize][column as usize];
                step += 1;
            }
            result.cells[row as usize][column as usize] = total;
            column += 1;
        }
        row += 1;
    }
    result
}

fn trace(source: &Matrix) -> i64 {
    let mut total = 0;
    let mut index = 0;
    while index < source.size {
        total += source.cells[index as usize][index as usize];
        index += 1;
    }
    total
}

fn border(source: &Matrix) -> i64 {
    let mut total = 0;
    let mut index = 0;
    let last = source.size - 1;
    while index < source.size {
        total += source.cells[0][index as usize] + source.cells[last as usize][index as usize];
        index += 1;
    }
    total
}

fn main() {
    let size = 440;
    let left = filled(size, 31, 17);
    let right = filled(size, 13, 29);
    let product = multiplied(&left, &right);
    let chained = multiplied(&product, &left);

    println!("{}", product.cells[0][0]);
    println!("{}", product.cells[(size - 1) as usize][(size - 1) as usize]);
    println!("{}", trace(&product));
    println!("{}", trace(&chained));
    println!("{}", border(&chained));
    println!("{}", trace(&product) + trace(&chained) + border(&chained));
}
