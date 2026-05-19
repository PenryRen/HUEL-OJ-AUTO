#[allow(dead_code)]
fn unescape_str(input: &str) -> Result<String, String> {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }

        let Some(next) = chars.next() else {
            return Err("结尾处存在孤立的反斜杠 `\\`".to_string());
        };

        match next {
            '\\' => result.push('\\'),
            '"' => result.push('"'),
            '\'' => result.push('\''),
            'n' => result.push('\n'),
            'r' => result.push('\r'),
            't' => result.push('\t'),
            '0' => result.push('\0'),
            'x' => {
                // 十六进制：\xNN
                let hi = chars
                    .next()
                    .ok_or_else(|| "不完整的十六进制转义：缺少第一个数字".to_string())?;
                let lo = chars
                    .next()
                    .ok_or_else(|| "不完整的十六进制转义：缺少第二个数字".to_string())?;
                let hex = format!("{hi}{lo}");
                let val = u8::from_str_radix(&hex, 16)
                    .map_err(|_| format!("非法的十六进制转义：\\x{hex}"))?;
                result.push(val as char);
            }
            'u' => {
                // Unicode：\u{XXXX}
                let open = chars
                    .next()
                    .ok_or_else(|| "不完整的 Unicode 转义：缺少 `{`".to_string())?;
                if open != '{' {
                    return Err("非法的 Unicode 转义：`\\u` 后必须紧跟 `{`".to_string());
                }

                let mut code_point = String::new();
                while let Some(&ch) = chars.peek() {
                    chars.next();
                    if ch == '}' {
                        break;
                    }
                    code_point.push(ch);
                }

                if code_point.is_empty() {
                    return Err("空的 Unicode 转义：`\\u{}`".to_string());
                }

                let val = u32::from_str_radix(&code_point, 16)
                    .map_err(|_| format!("非法的 Unicode 码点：{code_point}"))?;

                let Some(ch) = char::from_u32(val) else {
                    return Err(format!("无效的 Unicode 码点：U+{val:04X}"));
                };
                result.push(ch);
            }
            other => {
                // 未知转义，保持行为简单：报错，或者也可以直接原样输出
                return Err(format!("不支持的转义序列：\\{other}"));
            }
        }
    }

    Ok(result)
}

/// 处理形如 ```c\n...\n``` 这样的整体输入：
/// 1. 去掉前后的 ``` 包裹
/// 2. 去掉第一行的语言标记（例如 c）
/// 3. 直接对代码文本做 Base64 编码（不再额外解析转义序列，避免破坏诸如 `\n` 这样的代码）
pub fn encode_escaped_code_to_base64(input: &str) -> Result<String, String> {
    let mut s = input.trim();

    // 去掉外层 ``` 包裹
    if s.starts_with("```") && s.ends_with("```") && s.len() >= 6 {
        s = &s[3..s.len() - 3];
        s = s.trim();
    }

    // 去掉第一行语言标记（例如：c、cpp、rust 等）
    if let Some(pos) = s.find('\n') {
        let (first_line, rest) = s.split_at(pos);
        let lang = first_line.trim();
        if !lang.is_empty() {
            // 把语言标记整行丢弃，只保留后面的代码部分
            s = rest.trim_start_matches('\n').trim_start();
        }
    }

    // 注意：这里不再调用 `unescape_str`，
    // 直接对 AI 返回的代码文本做 Base64 编码，
    // 避免把代码中的 `\n` 等转义错误地变成真实换行。
    use base64::{Engine as _, engine::general_purpose};
    Ok(general_purpose::STANDARD.encode(s.as_bytes()))
}
