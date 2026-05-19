use std::io::{self, Write};
use std::path::Path;

mod api;
mod config;
mod utils;

use api::{ErrorContext, OjClient, ProblemData, login};
use config::{AiModelProfile, AppConfig, mask_api_key};
use std::time::Duration;
use utils::encode_escaped_code_to_base64;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg_path = config::config_path();
    let mut app_cfg = config::load_or_create_config(&cfg_path)?;

    if app_cfg.account.username.trim().is_empty() || app_cfg.account.password.trim().is_empty() {
        return Err(
            "请在 oj-auto.toml 的 [account] 中填写 username 与 password。"
                .into(),
        );
    }

    println!("正在登录...");
    let login_data = login(
        &app_cfg.account.base_url,
        &app_cfg.account.username,
        &app_cfg.account.password,
    )
    .await?;
    println!(
        "登录成功，用户 id={}，classId={}",
        login_data.id, login_data.classId
    );

    let client = OjClient::new(&app_cfg.account.base_url, login_data);
    interactive_loop(&client, &mut app_cfg, &cfg_path).await?;
    Ok(())
}

/// `exam_id` 为 `Some` 时使用 `POST /v1/submission/exam/{exam_id}`；平时练习题为 `None`，走 `/v1/submission`。
async fn fetch_and_print_problem(
    client: &OjClient,
    problem_type: i32,
    problem_id: i64,
    exam_id: Option<i64>,
    ai: &AiModelProfile,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("正在获取题目...");
    let problem: ProblemData = client.get_problem(problem_type, problem_id).await?;
    println!("题目：{}", problem.title);

    println!("正在向 AI 请求解答代码...");
    let ai_md = client.get_ai(&problem, ai).await?;
    println!("AI 原始返回（Markdown）：\n{}", ai_md);

    match encode_escaped_code_to_base64(&ai_md) {
        Ok(b64) => {
            println!("\n===== Base64 编码后的代码 =====");
            println!("{}", b64);

            println!("\n正在向 OJ 提交代码...");
            //提交代码语言为c语言,可以根据需要修改.
            let submit = match exam_id {
                Some(eid) => {
                    println!("（考试提交：exam_id={}）", eid);
                    client
                        .submit_exam_solution(eid, problem_id, 52, &b64)
                        .await?
                }
                None => client.submit_solution(problem_id, 52, &b64).await?,
            };
            println!(
                "提交成功，submissionId={}，status={}，描述：{}",
                submit.submission_id, submit.status, submit.judge_info.description
            );
        }
        Err(e) => {
            eprintln!("AI 代码处理失败: {}", e);
        }
    }

    Ok(())
}

async fn interactive_loop(
    client: &OjClient,
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        println!();
        println!("==============================");
        println!(" Rust OJ 自动刷题 - 交互界面 ");
        println!("==============================");
        match app_cfg.active_model() {
            Ok(m) => {
                println!(
                    "当前使用：{} → {} @ {}",
                    m.name,
                    m.model,
                    m.base_url.trim_end_matches('/')
                );
                println!("API Key：{}", mask_api_key(&m.api_key));
            }
            Err(e) => println!("当前模型：{}", e),
        }
        println!("1. 单题获取并提交");
        println!("2. 批量获取并提交（按题号区间）");
        println!("3. 考试模式：未完成且未结束的考试（自动拉题并提交编程题）");
        println!("4. AI 模型与接口（OpenAI 兼容，写入 oj-auto.toml）");
        println!("5. 自动完成未通过题目（最多 3 轮重试）");
        println!("6. 退出");
        print!("请输入选项编号：");
        io::stdout().flush()?;

        let mut choice = String::new();
        io::stdin().read_line(&mut choice)?;
        let choice = choice.trim();

        match choice {
            "1" => {
                let ai = match app_cfg.active_model() {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("{}", e);
                        continue;
                    }
                };
                let problem_type = read_i32_with_default("请输入题目类型(默认 1 编程题)：", 1)?;
                let problem_id = read_i64("请输入题目 ID(题目序号)：")?;
                if let Err(e) =
                    fetch_and_print_problem(client, problem_type, problem_id, None, ai).await
                {
                    eprintln!("获取/提交题目失败：{}", e);
                }
            }
            "2" => {
                let ai = match app_cfg.active_model() {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("{}", e);
                        continue;
                    }
                };
                let problem_type = read_i32_with_default("请输入题目类型(默认 1 编程题)：", 1)?;
                let start_id = read_i64("请输入开始题目 ID：")?;
                let end_id = read_i64("请输入结束题目 ID：")?;
                if let Err(e) =
                    batch_fetch_and_submit(client, problem_type, start_id, end_id, ai).await
                {
                    eprintln!("批量获取/提交过程出错：{}", e);
                }
            }
            "3" => {
                let ai = match app_cfg.active_model() {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("{}", e);
                        continue;
                    }
                };
                if let Err(e) = exam_auto_submit_unfinished(client, ai).await {
                    eprintln!("考试自动提交过程出错：{}", e);
                }
            }
            "4" => {
                if let Err(e) = configure_ai_interactive(app_cfg, cfg_path) {
                    eprintln!("保存 AI 配置失败：{}", e);
                }
            }
            "5" => {
                let ai = match app_cfg.active_model() {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("{}", e);
                        continue;
                    }
                };
                if let Err(e) = auto_complete_unfinished(client, ai).await {
                    eprintln!("自动完成未通过题目过程出错：{}", e);
                }
            }
            "6" => {
                println!("已退出。");
                break;
            }
            _ => {
                println!("无效选项，请重新输入。");
            }
        }
    }

    Ok(())
}

fn configure_ai_interactive(
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        println!("\n—— AI 模型与接口（POST {{base_url}}/chat/completions）——");
        println!("当前选用：{}", app_cfg.active);
        if app_cfg.models.is_empty() {
            println!("（模型列表为空，请添加至少一条 [[models]]）");
        }
        for (i, m) in app_cfg.models.iter().enumerate() {
            let mark = if m.name == app_cfg.active {
                "  ← 当前"
            } else {
                ""
            };
            println!(
                "  [{}] {} → {} @ {}{}",
                i + 1,
                m.name,
                m.model,
                m.base_url.trim_end_matches('/'),
                mark
            );
        }
        println!("1. 切换当前使用的模型");
        println!("2. 添加模型");
        println!("3. 编辑模型");
        println!("4. 删除模型");
        println!("5. 从预设快速添加（DeepSeek / OpenAI）");
        println!("0. 返回主菜单");
        print!("请选择：");
        io::stdout().flush()?;

        let mut choice = String::new();
        io::stdin().read_line(&mut choice)?;
        match choice.trim() {
            "1" => switch_active_model(app_cfg, cfg_path)?,
            "2" => add_model_interactive(app_cfg, cfg_path)?,
            "3" => edit_model_interactive(app_cfg, cfg_path)?,
            "4" => remove_model_interactive(app_cfg, cfg_path)?,
            "5" => add_preset_interactive(app_cfg, cfg_path)?,
            "0" => break,
            _ => println!("无效选项。"),
        }
    }
    Ok(())
}

fn switch_active_model(
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if app_cfg.models.is_empty() {
        println!("没有可切换的模型。");
        return Ok(());
    }
    print!("输入模型 name，或序号 1-{}：", app_cfg.models.len());
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let t = buf.trim();
    if let Ok(n) = t.parse::<usize>() {
        if n >= 1 && n <= app_cfg.models.len() {
            app_cfg.active = app_cfg.models[n - 1].name.clone();
            config::save_config(cfg_path, app_cfg)?;
            println!("已切换当前模型为：{}", app_cfg.active);
        } else {
            println!("序号超出范围。");
        }
    } else if app_cfg.models.iter().any(|m| m.name == t) {
        app_cfg.active = t.to_string();
        config::save_config(cfg_path, app_cfg)?;
        println!("已切换当前模型为：{}", app_cfg.active);
    } else {
        println!("未找到该模型。");
    }
    Ok(())
}

fn add_model_interactive(
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    print!("新模型配置名称（唯一，如 deepseek、work）：");
    io::stdout().flush()?;
    let mut name = String::new();
    io::stdin().read_line(&mut name)?;
    let name = name.trim().to_string();
    if name.is_empty() {
        println!("名称不能为空。");
        return Ok(());
    }
    if app_cfg.models.iter().any(|m| m.name == name) {
        println!("名称已存在。");
        return Ok(());
    }

    let base_url = read_optional_line("base_url", "https://api.deepseek.com/v1")?;
    let model = read_optional_line("model（API 模型 id）", "deepseek-chat")?;
    print!("api_key（必填）：");
    io::stdout().flush()?;
    let mut kb = String::new();
    io::stdin().read_line(&mut kb)?;
    let api_key = kb.trim().to_string();
    let temperature = read_optional_f64("temperature", 0.3)?;

    app_cfg.models.push(AiModelProfile {
        name,
        base_url,
        api_key,
        model,
        temperature,
    });
    app_cfg.normalize();
    config::save_config(cfg_path, app_cfg)?;
    println!("已保存：{}", cfg_path.display());
    Ok(())
}

fn edit_model_interactive(
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if app_cfg.models.is_empty() {
        println!("没有可编辑的模型。");
        return Ok(());
    }
    print!("要编辑的序号（1-{}）：", app_cfg.models.len());
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let n: usize = match buf.trim().parse() {
        Ok(v) if v >= 1 && v <= app_cfg.models.len() => v,
        _ => {
            println!("无效序号。");
            return Ok(());
        }
    };
    let idx = n - 1;
    let cur = app_cfg.models[idx].clone();

    println!("（回车保留原值）");
    let name = read_optional_line("name（唯一标识）", &cur.name)?;
    if app_cfg
        .models
        .iter()
        .enumerate()
        .any(|(i, m)| i != idx && m.name == name)
    {
        println!("名称与其他模型冲突。");
        return Ok(());
    }
    let base_url = read_optional_line("base_url", &cur.base_url)?;
    let model = read_optional_line("model", &cur.model)?;
    let key_hint = if cur.api_key.is_empty() {
        "（未设置）".to_string()
    } else {
        mask_api_key(&cur.api_key)
    };
    print!("api_key（当前：{}，回车保留）：", key_hint);
    io::stdout().flush()?;
    let mut kb = String::new();
    io::stdin().read_line(&mut kb)?;
    let kt = kb.trim();
    let api_key = if kt.is_empty() {
        cur.api_key.clone()
    } else {
        kt.to_string()
    };
    let temperature = read_optional_f64("temperature", cur.temperature)?;

    let was_active = app_cfg.models[idx].name == app_cfg.active;
    app_cfg.models[idx] = AiModelProfile {
        name: name.clone(),
        base_url,
        api_key,
        model,
        temperature,
    };
    if was_active {
        app_cfg.active = name;
    }
    app_cfg.normalize();
    config::save_config(cfg_path, app_cfg)?;
    println!("已保存：{}", cfg_path.display());
    Ok(())
}

fn remove_model_interactive(
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if app_cfg.models.len() <= 1 {
        println!("至少保留一个模型。");
        return Ok(());
    }
    print!("要删除的序号（1-{}）：", app_cfg.models.len());
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let n: usize = match buf.trim().parse() {
        Ok(v) if v >= 1 && v <= app_cfg.models.len() => v,
        _ => {
            println!("无效序号。");
            return Ok(());
        }
    };
    let removed = app_cfg.models.remove(n - 1);
    if removed.name == app_cfg.active {
        app_cfg.active = app_cfg.models[0].name.clone();
    }
    app_cfg.normalize();
    config::save_config(cfg_path, app_cfg)?;
    println!("已删除「{}」，已保存：{}", removed.name, cfg_path.display());
    Ok(())
}

fn add_preset_interactive(
    app_cfg: &mut AppConfig,
    cfg_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("1) DeepSeek  https://api.deepseek.com/v1  + deepseek-chat");
    println!("2) OpenAI    https://api.openai.com/v1  + gpt-4o-mini");
    print!("请选择预设：");
    io::stdout().flush()?;
    let mut p = String::new();
    io::stdin().read_line(&mut p)?;
    let (base_url, model) = match p.trim() {
        "1" => (
            "https://api.deepseek.com/v1".to_string(),
            "deepseek-chat".to_string(),
        ),
        "2" => (
            "https://api.openai.com/v1".to_string(),
            "gpt-4o-mini".to_string(),
        ),
        _ => {
            println!("已取消。");
            return Ok(());
        }
    };

    print!("新模型配置名称（唯一）：");
    io::stdout().flush()?;
    let mut name = String::new();
    io::stdin().read_line(&mut name)?;
    let name = name.trim().to_string();
    if name.is_empty() {
        println!("名称不能为空。");
        return Ok(());
    }
    if app_cfg.models.iter().any(|m| m.name == name) {
        println!("名称已存在。");
        return Ok(());
    }

    print!("api_key：");
    io::stdout().flush()?;
    let mut kb = String::new();
    io::stdin().read_line(&mut kb)?;
    let api_key = kb.trim().to_string();

    app_cfg.models.push(AiModelProfile {
        name,
        base_url,
        api_key,
        model,
        temperature: 0.3,
    });
    app_cfg.normalize();
    config::save_config(cfg_path, app_cfg)?;
    println!("已保存：{}", cfg_path.display());
    Ok(())
}

fn read_optional_line(prompt: &str, current: &str) -> Result<String, Box<dyn std::error::Error>> {
    print!("{}（当前：{}，回车保留）：", prompt, current);
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let t = buf.trim();
    if t.is_empty() {
        Ok(current.to_string())
    } else {
        Ok(t.to_string())
    }
}

fn read_optional_f64(prompt: &str, current: f64) -> Result<f64, Box<dyn std::error::Error>> {
    print!("{}（当前：{}，回车保留）：", prompt, current);
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let t = buf.trim();
    if t.is_empty() {
        Ok(current)
    } else {
        Ok(t.parse::<f64>()?)
    }
}

fn read_i32_with_default(prompt: &str, default: i32) -> Result<i32, Box<dyn std::error::Error>> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let trimmed = buf.trim();
    if trimmed.is_empty() {
        Ok(default)
    } else {
        Ok(trimmed.parse::<i32>()?)
    }
}

fn read_i64(prompt: &str) -> Result<i64, Box<dyn std::error::Error>> {
    loop {
        print!("{prompt}");
        io::stdout().flush()?;
        let mut buf = String::new();
        io::stdin().read_line(&mut buf)?;
        let trimmed = buf.trim();
        match trimmed.parse::<i64>() {
            Ok(v) => return Ok(v),
            Err(_) => {
                println!("请输入有效的整数 ID。");
            }
        }
    }
}

/// 批量答题：按题号区间依次获取题目、请求 AI、提交
async fn batch_fetch_and_submit(
    client: &OjClient,
    problem_type: i32,
    start_id: i64,
    end_id: i64,
    ai: &AiModelProfile,
) -> Result<(), Box<dyn std::error::Error>> {
    if start_id > end_id {
        println!("开始题号大于结束题号，将自动交换两者。");
    }
    let (from, to) = if start_id <= end_id {
        (start_id, end_id)
    } else {
        (end_id, start_id)
    };

    for pid in from..=to {
        println!("\n==============================");
        println!("正在处理题目 ID {} ...", pid);
        if let Err(e) = fetch_and_print_problem(client, problem_type, pid, None, ai).await {
            eprintln!("题目 ID {} 处理失败：{}，继续下一个。", pid, e);
        } else {
            println!("题目 ID {} 处理完成。", pid);
        }
    }

    println!("\n区间 [{}, {}] 内所有题目处理结束。", from, to);
    Ok(())
}

/// 筛选：考试在时间维度上未结束（`end == false`），且列表可见（`hidden == false`）。
fn exam_should_auto_submit(row: &api::ExamRow) -> bool {
    !row.end && !row.hidden
}

/// 拉取考试列表，对每场符合条件的考试拉取编程题并走 AI + 提交
async fn exam_auto_submit_unfinished(
    client: &OjClient,
    ai: &AiModelProfile,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("正在获取考试列表...");
    let exams = client.get_exam_list_all().await?;
    let targets: Vec<_> = exams
        .iter()
        .filter(|e| exam_should_auto_submit(e))
        .collect();

    if targets.is_empty() {
        println!("没有符合「未结束且未隐藏」条件的考试。");
        return Ok(());
    }

    println!("共 {} 场考试待处理：", targets.len());
    for e in &targets {
        println!(
            "  - [{}] {} ({} ~ {})",
            e.id, e.name, e.start_time, e.end_time
        );
    }

    for exam in targets {
        println!("\n========== 考试 [{}] {} ==========", exam.id, exam.name);
        let items = match client.get_exam_detail(exam.id).await {
            Ok(v) => v,
            Err(e) => {
                eprintln!("获取考试题目列表失败：{}，跳过本场。", e);
                continue;
            }
        };

        let coding: Vec<_> = items.into_iter().filter(|p| p.problem_kind == 0).collect();

        if coding.is_empty() {
            println!("本场无编程题（type=0），跳过。");
            continue;
        }

        println!("本场共 {} 道编程题。", coding.len());
        // 与单题一致：problem_type_index=1 -> basic
        let problem_type = 1;
        for p in coding {
            println!("\n--- 第 {} 题（题目 id={}）---", p.index, p.id);
            if let Err(e) =
                fetch_and_print_problem(client, problem_type, p.id, Some(exam.id), ai).await
            {
                eprintln!("题目 {} 处理失败：{}，继续下一题。", p.id, e);
            }
        }
        println!("考试 [{}] 处理完毕。", exam.id);
    }

    println!("\n全部待处理考试已跑完。");
    Ok(())
}

/// 自动完成未通过的编程题：最多 3 轮，每轮间隔 60 秒
async fn auto_complete_unfinished(
    client: &OjClient,
    ai: &AiModelProfile,
) -> Result<(), Box<dyn std::error::Error>> {
    const MAX_ROUNDS: i32 = 3;
    const WAIT_SECS: u64 = 60;

    for round in 1..=MAX_ROUNDS {
        println!(
            "\n========== 第 {} 轮（共 {} 轮）==========",
            round, MAX_ROUNDS
        );
        println!("正在获取未通过题目列表...");
        let unaccepted = client.get_all_unaccepted_problems().await?;

        if unaccepted.is_empty() {
            println!("所有题目均已通过！");
            return Ok(());
        }

        println!(
            "本轮共 {} 道未通过题目：{}",
            unaccepted.len(),
            unaccepted
                .iter()
                .map(|p| format!("{}({})", p.id, p.title))
                .collect::<Vec<_>>()
                .join("、")
        );

        for row in &unaccepted {
            println!("\n--- 题目 {} 「{}」---", row.id, row.title);

            let problem = match client.get_problem(1, row.id).await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("获取题目详情失败：{}，跳过。", e);
                    continue;
                }
            };

            let error_ctx = fetch_error_context(client, row.id).await;

            let ai_md = match &error_ctx {
                Some(ctx) => {
                    println!("发现历史错误提交，携带错误上下文请求 AI 修正...");
                    client.get_ai_with_error_context(&problem, ctx, ai).await
                }
                None => {
                    println!("无历史错误提交，首次请求 AI 解答...");
                    client.get_ai(&problem, ai).await
                }
            };

            let ai_md = match ai_md {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("AI 请求失败：{}，跳过。", e);
                    continue;
                }
            };

            match encode_escaped_code_to_base64(&ai_md) {
                Ok(b64) => match client.submit_solution(row.id, 52, &b64).await {
                    Ok(submit) => {
                        println!(
                            "提交成功，submissionId={}，status={}，描述：{}",
                            submit.submission_id, submit.status, submit.judge_info.description
                        );
                    }
                    Err(e) => {
                        eprintln!("提交失败：{}", e);
                    }
                },
                Err(e) => {
                    eprintln!("AI 代码处理失败：{}", e);
                }
            }
        }

        if round < MAX_ROUNDS {
            println!(
                "\n第 {} 轮提交完毕，等待 {} 秒后重新检查通过情况...",
                round, WAIT_SECS
            );
            tokio::time::sleep(Duration::from_secs(WAIT_SECS)).await;
        }
    }

    println!("\n========== 最终检查 ==========");
    let still_unaccepted = client.get_all_unaccepted_problems().await?;
    if still_unaccepted.is_empty() {
        println!("所有题目均已通过！");
    } else {
        println!(
            "经过 {} 轮尝试后，仍有 {} 道题目未通过：",
            MAX_ROUNDS,
            still_unaccepted.len()
        );
        for p in &still_unaccepted {
            println!("  - 题目 {} 「{}」", p.id, p.title);
        }
    }

    Ok(())
}

/// 查询某题最近一次非通过（status != 3）的提交，返回错误上下文（解码后的源码 + 失败用例）
async fn fetch_error_context(client: &OjClient, problem_id: i64) -> Option<ErrorContext> {
    let history = client
        .get_submission_history(problem_id, 1, 10)
        .await
        .ok()?;

    let latest_wrong = history.rows.iter().find(|r| r.status != 3)?;

    let result = client.get_submission_result(latest_wrong.id).await.ok()?;

    use base64::{Engine as _, engine::general_purpose};
    let decoded = general_purpose::STANDARD
        .decode(&result.source_code)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| result.source_code.clone());

    let failed_tests: Vec<_> = result
        .judge_info
        .test_instances
        .into_iter()
        .filter(|t| !t.right)
        .collect();

    if failed_tests.is_empty() && decoded.is_empty() {
        return None;
    }

    Some(ErrorContext {
        source_code: decoded,
        failed_tests,
    })
}
