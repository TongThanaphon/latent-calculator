pub fn expand(input: &str) -> String {
    if !input.contains('\\') {
        return input.to_string();
    }

    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b != b'\\' {
            out.push(b as char);
            i += 1;
            continue;
        }
        if i + 1 >= bytes.len() {
            out.push('\\');
            break;
        }
        let next = bytes[i + 1];
        if !next.is_ascii_alphabetic() {
            out.push(escape_char(next));
            i += 2;
            continue;
        }
        let mut j = i + 1;
        while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
            j += 1;
        }
        let name = &input[i + 1..j];
        i = expand_command(name, input, j, &mut out);
    }
    out
}

fn escape_char(b: u8) -> char {
    match b {
        b'$' | b'%' | b'{' | b'}' | b'#' | b'&' | b'_' | b'\\' => b as char,
        other => other as char,
    }
}

fn expand_command(name: &str, src: &str, j: usize, out: &mut String) -> usize {
    let mut single = |c: char, next: usize| {
        out.push(c);
        next
    };
    match name {
        "times" | "cdot" => single('*', j),
        "div" => single('/', j),
        "pi" => {
            out.push_str(" pi ");
            j
        }
        "left" | "right" => j, // drop the qualifier; the bracket char follows
        "," | ";" | ":" | "!" | "quad" | "qquad" => single(' ', j),
        "frac" | "dfrac" | "tfrac" => {
            let (a, k) = read_group(src, j);
            let (b, k) = read_group(src, k);
            out.push_str("( ");
            out.push_str(&expand(&a));
            out.push_str(" ) / ( ");
            out.push_str(&expand(&b));
            out.push_str(" )");
            k
        }
        _ => {
            // unknown command: pass through verbatim including the backslash
            out.push('\\');
            out.push_str(name);
            j
        }
    }
}

fn read_group(src: &str, mut at: usize) -> (String, usize) {
    let bytes = src.as_bytes();
    while at < bytes.len() && bytes[at].is_ascii_whitespace() {
        at += 1;
    }
    if at >= bytes.len() || bytes[at] != b'{' {
        return (String::new(), at);
    }
    let start = at + 1;
    let mut depth = 1;
    let mut k = start;
    while k < bytes.len() {
        match bytes[k] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return (src[start..k].trim().to_string(), k + 1);
                }
            }
            _ => {}
        }
        k += 1;
    }
    (src[start..].trim().to_string(), k)
}
