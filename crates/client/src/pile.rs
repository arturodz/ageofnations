//! Places pictures on a sheet. The game does it for each match, and `spritegen` for what is always loaded.

/// A place for each picture, given as width and height, on a sheet `width` wide, and the rows it takes. Pictures lie `gap`
/// apart and at multiples of it.
pub fn arrange(sizes: &[(u32, u32)], width: u32, gap: u32) -> (Vec<(u32, u32)>, u32) {
    let sizes: Vec<(u32, u32)> = sizes.iter().map(|s| (s.0.next_multiple_of(gap), s.1.next_multiple_of(gap))).collect();
    // The lowest gap in the pile takes the tallest picture that fits it, the widest of those, until all are placed.
    let mut pile = vec![gap; width as usize];
    let mut spots = vec![(0, 0); sizes.len()];
    let mut left: Vec<usize> = (0..sizes.len()).collect();
    left.sort_by_key(|&i| std::cmp::Reverse((sizes[i].1, sizes[i].0)));
    let edge = gap as usize;
    while !left.is_empty() {
        let y = *pile[edge..].iter().min().unwrap();
        let x = pile[edge..].iter().position(|h| *h == y).unwrap() + edge;
        let room = pile[x..].iter().take_while(|h| **h == y).count();
        let Some(n) = left.iter().position(|&i| (sizes[i].0 + gap) as usize <= room) else {
            let beside = [if x > edge { pile[x - 1] } else { u32::MAX }, *pile.get(x + room).unwrap_or(&u32::MAX)];
            let up = *beside.iter().min().unwrap();
            assert!(up < u32::MAX, "a picture is wider than the sheet");
            pile[x..x + room].fill(up);
            continue;
        };
        let i = left.remove(n);
        spots[i] = (x as u32, y);
        pile[x..x + (sizes[i].0 + gap) as usize].fill(y + sizes[i].1 + gap);
    }
    (spots, *pile.iter().max().unwrap())
}

#[test]
fn pictures_never_touch() {
    let sizes: Vec<(u32, u32)> = (0..300).map(|i| (2 + i * 37 % 90, 2 + i * 53 % 120)).collect();
    let (spots, rows) = arrange(&sizes, 512, 2);
    for (i, (&(w, h), &(x, y))) in sizes.iter().zip(&spots).enumerate() {
        assert!(x >= 2 && y >= 2 && x % 2 + y % 2 == 0 && x + w <= 510 && y + h <= rows - 2);
        for (&(v, k), &(p, q)) in sizes.iter().zip(&spots).take(i) { assert!(x + w + 2 <= p || p + v + 2 <= x || y + h + 2 <= q || q + k + 2 <= y) }
    }
    assert!(rows * 512 < sizes.iter().map(|s| (s.0 + 2) * (s.1 + 2)).sum::<u32>() * 6 / 5);
}
