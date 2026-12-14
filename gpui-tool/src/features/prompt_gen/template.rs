//! AI提示词生成器 —— 模板解析与变量替换

use super::model::UserSection;

pub fn parse_user_sections(input: &str) -> Vec<UserSection> {
    let mut sections = Vec::new();
    let mut current_name = String::new();
    let mut current_content = String::new();
    let mut in_section = false;

    for line in input.lines() {
        if let Some(rest) = line.strip_prefix('#') {
            if in_section && !current_name.is_empty() {
                sections.push(UserSection {
                    var_name: current_name.clone(),
                    content: trim_trailing_newline(&current_content),
                });
            }
            current_name = rest.trim().to_string();
            current_content = String::new();
            in_section = !current_name.is_empty();
        } else if in_section {
            if !current_content.is_empty() { current_content.push('\n'); }
            current_content.push_str(line);
        }
    }

    if in_section && !current_name.is_empty() {
        sections.push(UserSection { var_name: current_name, content: trim_trailing_newline(&current_content) });
    }
    sections
}

pub fn sections_to_text(sections: &[UserSection]) -> String {
    let mut text = String::new();
    for (i, section) in sections.iter().enumerate() {
        if i > 0 { text.push('\n'); }
        text.push_str(&format!("#{}\n{}", section.var_name, section.content));
    }
    text
}

pub fn render_template(template: &str, sections: &[UserSection], raw_input: &str) -> String {
    let mut result = template.to_string();
    result = result.replace("${input}", raw_input);
    let user_prompt = sections.iter().map(|s| s.content.as_str()).collect::<Vec<_>>().join("\n");
    result = result.replace("${user_prompt}", &user_prompt);
    for section in sections {
        result = result.replace(&format!("${{{}}}", section.var_name), &section.content);
    }
    result
}

fn trim_trailing_newline(s: &str) -> String { s.trim_end_matches('\n').to_string() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_single_section() {
        let sections = parse_user_sections("#role\n你是一个助手");
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].var_name, "role");
        assert_eq!(sections[0].content, "你是一个助手");
    }

    #[test]
    fn test_render_template() {
        let sections = vec![
            UserSection { var_name: "role".into(), content: "助手".into() },
            UserSection { var_name: "task".into(), content: "翻译".into() },
        ];
        let result = render_template("你是${role}，请${task}", &sections, "");
        assert!(result.contains("你是助手"));
        assert!(result.contains("请翻译"));
    }
}
