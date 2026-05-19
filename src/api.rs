use crate::config::AiModelProfile;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginResponse {
    pub code: i32,
    pub message: String,
    pub data: LoginData,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoginData {
    pub authorization: String,
    #[serde(rename = "type")]
    pub id: i64,
    pub classId: i64,
}

#[derive(Debug, Deserialize)]
pub struct ProblemResponse {
    pub code: i32,
    pub message: String,
    pub data: ProblemData,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ProblemData {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub input: String,
    pub output: String,
    pub sampleInput: String,
    pub sampleOutput: String,
    pub difficulty: i32,
    pub edition: String,
    pub isShowPrompt: bool,
}

#[derive(Debug, Deserialize)]
pub struct AiMessage {
    pub role: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct AiChoice {
    pub index: i32,
    pub message: AiMessage,
    pub finish_reason: String,
}

#[derive(Debug, Deserialize)]
pub struct AiUsage {
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub total_tokens: i32,
}

#[derive(Debug, Deserialize)]
pub struct AiResponse {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub model: String,
    pub choices: Vec<AiChoice>,
    pub usage: Option<AiUsage>,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatCompletionRequest {
    model: String,
    temperature: f64,
    messages: Vec<ChatMessage>,
}

// ---------------- 提交相关结构 ----------------

#[derive(Debug, Serialize)]
pub struct SubmissionRequest {
    #[serde(rename = "languageId")]
    pub language_id: i32,
    #[serde(rename = "problemId")]
    pub problem_id: String,
    #[serde(rename = "sourceCode")]
    pub source_code: String,
}

#[derive(Debug, Deserialize)]
pub struct JudgeInfo {
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmissionData {
    #[serde(rename = "submissionId")]
    pub submission_id: i64,
    pub status: i32,
    #[serde(rename = "judgeInfo")]
    pub judge_info: JudgeInfo,
}

#[derive(Debug, Deserialize)]
pub struct SubmissionResponse {
    pub code: i32,
    pub message: String,
    pub data: SubmissionData,
}

// ---------------- 考试列表 / 详情 ----------------

/// 考试列表中的一条记录（`/v1/exam/page/{page}/{size}`）
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExamRow {
    pub id: i64,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    /// 考试是否已结束（时间维度）
    pub end: bool,
    pub status: i32,
    pub hidden: bool,
    /// 部分考试有成绩字段，无则省略
    #[serde(default)]
    pub score: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ExamPageData {
    pub total: i64,
    pub rows: Vec<ExamRow>,
}

#[derive(Debug, Deserialize)]
pub struct ExamPageResponse {
    pub code: i32,
    pub message: String,
    pub data: ExamPageData,
}

/// 某场考试中的题目项（`/v1/exam/detail/{id}`）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamProblemItem {
    pub index: i32,
    pub id: i64,
    /// 0 = 编程题
    #[serde(rename = "type")]
    pub problem_kind: i32,
}

#[derive(Debug, Deserialize)]
pub struct ExamDetailResponse {
    pub code: i32,
    pub message: String,
    pub data: Vec<ExamProblemItem>,
}

// ---------------- 题目列表（分页） ----------------

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProblemListRow {
    pub id: i64,
    pub title: String,
    pub accepted: bool,
    pub difficulty: i32,
    #[serde(default)]
    pub prompt_count: Option<i32>,
    #[serde(default)]
    pub submission_count: Option<i64>,
    #[serde(default)]
    pub accepted_count: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ProblemListPageData {
    pub total: i64,
    pub rows: Vec<ProblemListRow>,
}

#[derive(Debug, Deserialize)]
pub struct ProblemListPageResponse {
    pub code: i32,
    pub message: String,
    pub data: ProblemListPageData,
}

// ---------------- 提交历史（分页） ----------------

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionHistoryRow {
    pub id: i64,
    pub status: i32,
    pub language: String,
    pub submit_time: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmissionHistoryPageData {
    pub total: i64,
    pub rows: Vec<SubmissionHistoryRow>,
}

#[derive(Debug, Deserialize)]
pub struct SubmissionHistoryPageResponse {
    pub code: i32,
    pub message: String,
    pub data: SubmissionHistoryPageData,
}

// ---------------- 提交详情 ----------------

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TestInstance {
    #[serde(default)]
    pub input: String,
    pub expected_output: String,
    pub output: String,
    pub right: bool,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionResultJudgeInfo {
    pub description: String,
    #[serde(default)]
    pub test_instances: Vec<TestInstance>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionResultData {
    pub source_code: String,
    pub status: i32,
    pub judge_info: SubmissionResultJudgeInfo,
}

#[derive(Debug, Deserialize)]
pub struct SubmissionResultResponse {
    pub code: i32,
    pub message: String,
    pub data: SubmissionResultData,
}

/// 传递给 AI 的历史错误上下文
pub struct ErrorContext {
    pub source_code: String,
    pub failed_tests: Vec<TestInstance>,
}

#[derive(Debug)]
pub struct OjClient {
    http: Client,
    base_url: String,
    pub authorization: String,
    pub token: String,
    pub user_id: String,
}

impl OjClient {
    pub fn new(base_url: &str, login_data: LoginData) -> Self {
        let http = Client::new();
        let authorization = login_data.authorization.clone();
        let token = authorization.clone();
        let user_id = login_data.id.to_string();

        Self {
            http,
            base_url: base_url.to_string(),
            authorization,
            token,
            user_id,
        }
    }

    /// OpenAI 兼容：`POST {base_url}/chat/completions`
    pub async fn get_ai(
        &self,
        problem: &ProblemData,
        ai: &AiModelProfile,
    ) -> Result<String, Box<dyn std::error::Error>> {
        if ai.api_key.trim().is_empty() {
            return Err(
                "未配置 API 密钥：请在 oj-auto.toml 中填写 ai.api_key，或通过菜单「AI 模型与接口」设置。"
                    .into(),
            );
        }

        // 构造给 AI 的提示词，把题目关键信息组织进去
        let prompt = format!(
            "请根据下面的题目信息编写一段可以直接提交到 OJ 的 C 语言代码。\n\
题目标题: {title}\n\
题目描述: {desc}\n\
输入描述: {input}\n\
输出描述: {output}\n\
输入样例: {in_sample}\n\
输出样例: {out_sample}\n\
要求：\n\
1. 只输出一段完整的 C 代码。\n\
2. 使用 `#include <stdio.h>`，从标准输入读取数据，输出到标准输出,输出请符合题目要求输出.\n\
3. 不要添加任何额外说明文字。\n\
4. 请使用 Markdown 代码块形式输出，例如：```c\\n...\\n```。\
3. 不要添加注释。\n\
",
            title = problem.title,
            desc = problem.description,
            input = problem.input,
            output = problem.output,
            in_sample = problem.sampleInput,
            out_sample = problem.sampleOutput,
        );

        let req_body = ChatCompletionRequest {
            model: ai.model.clone(),
            temperature: ai.temperature,
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: prompt,
            }],
        };

        let url = format!("{}/chat/completions", ai.base_url.trim_end_matches('/'));

        let resp = self
            .http
            .post(&url)
            .header("Authorization", format!("Bearer {}", ai.api_key.trim()))
            .header("Content-Type", "application/json")
            .json(&req_body)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;

        if !status.is_success() {
            return Err(format!("AI 接口 HTTP 错误: {} - {}", status, body).into());
        }

        let parsed: AiResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析 AI 响应失败: {} - {}", e, body))?;

        if parsed.choices.is_empty() {
            return Err(format!("AI 响应中没有 choices: {}", body).into());
        }

        let content = parsed.choices[0].message.content.clone();
        Ok(content)
    }

    pub async fn get_problem(
        &self,
        problem_type_index: i32,
        problem_id: i64,
    ) -> Result<ProblemData, Box<dyn std::error::Error>> {
        let problem_type: &str;
        match problem_type_index {
            _ => problem_type = "basic",
        }
        let url = format!(
            "{}/v1/problem/{}/{}",
            self.base_url, problem_type, problem_id
        );

        //let cookie_header = format!("token={}; userId={}", self.token, self.user_id);

        let resp = self
            .http
            .get(&url)
            //.header("Authorization", format!("Bearer {}", self.authorization))
            //.header("Cookie", cookie_header)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;

        if !status.is_success() {
            return Err(format!("题目接口 HTTP 错误: {} - {}", status, body).into());
        }

        let parsed: ProblemResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析登录响应失败: {} - {}", e, body))?;

        if parsed.code != 200 {
            return Err(
                format!("登录失败: code={} message={}", parsed.code, parsed.message).into(),
            );
        }

        Ok(parsed.data)
    }

    /// 带登录态的 GET（Authorization + token/userId Cookie）
    async fn authorized_get(&self, url: &str) -> Result<String, Box<dyn std::error::Error>> {
        let cookie_header = format!("token={}; userId={}", self.token, self.user_id);
        let resp = self
            .http
            .get(url)
            .header("Authorization", &self.authorization)
            .header("Cookie", cookie_header)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            return Err(format!("HTTP 错误: {} - {}", status, body).into());
        }
        Ok(body)
    }

    /// 分页获取考试列表（单页）
    pub async fn get_exam_page(
        &self,
        page: i32,
        page_size: i32,
    ) -> Result<ExamPageData, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/exam/page/{}/{}", self.base_url, page, page_size);
        let body = self.authorized_get(&url).await?;
        let parsed: ExamPageResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析考试列表响应失败: {} - {}", e, body))?;
        if parsed.code != 200 {
            return Err(format!(
                "考试列表接口业务错误: code={} message={}",
                parsed.code, parsed.message
            )
            .into());
        }
        Ok(parsed.data)
    }

    /// 拉取全部考试（自动翻页）
    pub async fn get_exam_list_all(&self) -> Result<Vec<ExamRow>, Box<dyn std::error::Error>> {
        const PAGE_SIZE: i32 = 50;
        let mut all: Vec<ExamRow> = Vec::new();
        let mut page = 1i32;
        loop {
            let data = self.get_exam_page(page, PAGE_SIZE).await?;
            let total = data.total;
            if data.rows.is_empty() {
                break;
            }
            all.extend(data.rows);
            if all.len() as i64 >= total || page > 1000 {
                break;
            }
            page += 1;
        }
        Ok(all)
    }

    /// 获取指定考试的题目列表
    pub async fn get_exam_detail(
        &self,
        exam_id: i64,
    ) -> Result<Vec<ExamProblemItem>, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/exam/detail/{}", self.base_url, exam_id);
        let body = self.authorized_get(&url).await?;
        let parsed: ExamDetailResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析考试详情响应失败: {} - {}", e, body))?;
        if parsed.code != 200 {
            return Err(format!(
                "考试详情接口业务错误: code={} message={}",
                parsed.code, parsed.message
            )
            .into());
        }
        Ok(parsed.data)
    }

    /// 提交代码到 OJ `/v1/submission`
    pub async fn submit_solution(
        &self,
        problem_id: i64,
        language_id: i32,
        source_code_b64: &str,
    ) -> Result<SubmissionData, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/submission", self.base_url);

        let req_body = SubmissionRequest {
            language_id,
            problem_id: problem_id.to_string(),
            source_code: source_code_b64.to_string(),
        };

        let cookie_header = format!("token={}; userId={}", self.token, self.user_id);

        let resp = self
            .http
            .post(&url)
            .header("Authorization", format!("{}", self.authorization))
            .header("Cookie", cookie_header)
            .json(&req_body)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;

        if !status.is_success() {
            return Err(format!("提交接口 HTTP 错误: {} - {}", status, body).into());
        }

        let parsed: SubmissionResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析提交响应失败: {} - {}", e, body))?;

        if parsed.code != 200 {
            return Err(
                format!("提交失败: code={} message={}", parsed.code, parsed.message).into(),
            );
        }

        Ok(parsed.data)
    }

    /// 考试场景提交代码：`POST /v1/submission/exam/{exam_id}`，请求体与普通提交相同。
    pub async fn submit_exam_solution(
        &self,
        exam_id: i64,
        problem_id: i64,
        language_id: i32,
        source_code_b64: &str,
    ) -> Result<SubmissionData, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/submission/exam/{}", self.base_url, exam_id);

        let req_body = SubmissionRequest {
            language_id,
            problem_id: problem_id.to_string(),
            source_code: source_code_b64.to_string(),
        };

        let cookie_header = format!("token={}; userId={}", self.token, self.user_id);

        let resp = self
            .http
            .post(&url)
            .header("Authorization", format!("{}", self.authorization))
            .header("Cookie", cookie_header)
            .json(&req_body)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;

        if !status.is_success() {
            return Err(format!("考试提交接口 HTTP 错误: {} - {}", status, body).into());
        }

        let parsed: SubmissionResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析考试提交响应失败: {} - {}", e, body))?;

        if parsed.code != 200 {
            return Err(format!(
                "考试提交失败: code={} message={}",
                parsed.code, parsed.message
            )
            .into());
        }

        Ok(parsed.data)
    }

    // ---------------- 题目列表 ----------------

    pub async fn get_problem_list_page(
        &self,
        page: i32,
        page_size: i32,
    ) -> Result<ProblemListPageData, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/problem/page/{}/{}", self.base_url, page, page_size);
        let body = self.authorized_get(&url).await?;
        let parsed: ProblemListPageResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析题目列表响应失败: {} - {}", e, body))?;
        if parsed.code != 200 {
            return Err(format!(
                "题目列表接口业务错误: code={} message={}",
                parsed.code, parsed.message
            )
            .into());
        }
        Ok(parsed.data)
    }

    /// 翻页拉取所有未通过的题目
    pub async fn get_all_unaccepted_problems(
        &self,
    ) -> Result<Vec<ProblemListRow>, Box<dyn std::error::Error>> {
        const PAGE_SIZE: i32 = 50;
        let mut unaccepted: Vec<ProblemListRow> = Vec::new();
        let mut page = 1i32;
        loop {
            let data = self.get_problem_list_page(page, PAGE_SIZE).await?;
            let total = data.total;
            if data.rows.is_empty() {
                break;
            }
            unaccepted.extend(data.rows.into_iter().filter(|r| !r.accepted));
            if (page as i64) * (PAGE_SIZE as i64) >= total || page > 1000 {
                break;
            }
            page += 1;
        }
        Ok(unaccepted)
    }

    // ---------------- 提交历史 ----------------

    pub async fn get_submission_history(
        &self,
        problem_id: i64,
        page: i32,
        page_size: i32,
    ) -> Result<SubmissionHistoryPageData, Box<dyn std::error::Error>> {
        let url = format!(
            "{}/v1/submission/exam/self/0/{}/{}/{}",
            self.base_url, problem_id, page, page_size
        );
        let body = self.authorized_get(&url).await?;
        let parsed: SubmissionHistoryPageResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析提交历史响应失败: {} - {}", e, body))?;
        if parsed.code != 200 {
            return Err(format!(
                "提交历史接口业务错误: code={} message={}",
                parsed.code, parsed.message
            )
            .into());
        }
        Ok(parsed.data)
    }

    // ---------------- 提交详情 ----------------

    pub async fn get_submission_result(
        &self,
        submission_id: i64,
    ) -> Result<SubmissionResultData, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/submission/result/{}", self.base_url, submission_id);
        let body = self.authorized_get(&url).await?;
        let parsed: SubmissionResultResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析提交详情响应失败: {} - {}", e, body))?;
        if parsed.code != 200 {
            return Err(format!(
                "提交详情接口业务错误: code={} message={}",
                parsed.code, parsed.message
            )
            .into());
        }
        Ok(parsed.data)
    }

    // ---------------- 带错误上下文的 AI 调用 ----------------

    pub async fn get_ai_with_error_context(
        &self,
        problem: &ProblemData,
        error_ctx: &ErrorContext,
        ai: &AiModelProfile,
    ) -> Result<String, Box<dyn std::error::Error>> {
        if ai.api_key.trim().is_empty() {
            return Err("未配置 API 密钥：请在 oj-auto.toml 中填写 api_key。".into());
        }

        let mut failed_info = String::new();
        for (i, t) in error_ctx.failed_tests.iter().enumerate() {
            failed_info.push_str(&format!(
                "测试用例 {}：期望输出「{}」，实际输出「{}」\n",
                i + 1,
                t.expected_output,
                t.output
            ));
        }

        let prompt = format!(
            "请根据下面的题目信息编写一段可以直接提交到 OJ 的 C 语言代码。\n\
题目标题: {title}\n\
题目描述: {desc}\n\
输入描述: {input}\n\
输出描述: {output}\n\
输入样例: {in_sample}\n\
输出样例: {out_sample}\n\n\
以下是之前提交的代码（未通过）：\n\
```c\n{prev_code}\n```\n\n\
以下测试用例未通过：\n{failed}\n\
请根据错误信息修正代码，确保所有测试用例通过。\n\
要求：\n\
1. 只输出一段完整的 C 代码。\n\
2. 使用 `#include <stdio.h>`，从标准输入读取数据，输出到标准输出,输出请符合题目要求输出.\n\
3. 不要添加任何额外说明文字。\n\
4. 请使用 Markdown 代码块形式输出，例如：```c\\n...\\n```。\
5. 不要添加注释。\n\
",
            title = problem.title,
            desc = problem.description,
            input = problem.input,
            output = problem.output,
            in_sample = problem.sampleInput,
            out_sample = problem.sampleOutput,
            prev_code = error_ctx.source_code,
            failed = failed_info,
        );

        let req_body = ChatCompletionRequest {
            model: ai.model.clone(),
            temperature: ai.temperature,
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: prompt,
            }],
        };

        let url = format!("{}/chat/completions", ai.base_url.trim_end_matches('/'));

        let resp = self
            .http
            .post(&url)
            .header("Authorization", format!("Bearer {}", ai.api_key.trim()))
            .header("Content-Type", "application/json")
            .json(&req_body)
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;

        if !status.is_success() {
            return Err(format!("AI 接口 HTTP 错误: {} - {}", status, body).into());
        }

        let parsed: AiResponse = serde_json::from_str(&body)
            .map_err(|e| format!("解析 AI 响应失败: {} - {}", e, body))?;

        if parsed.choices.is_empty() {
            return Err(format!("AI 响应中没有 choices: {}", body).into());
        }

        Ok(parsed.choices[0].message.content.clone())
    }
}

pub async fn login(
    oj_base_url: &str,
    username: &str,
    password: &str,
) -> Result<LoginData, Box<dyn std::error::Error>> {
    let client = Client::new();
    let req_body = LoginRequest {
        username: username.to_string(),
        password: password.to_string(),
    };

    let login_url = format!("{}/v1/login", oj_base_url.trim_end_matches('/'));
    let resp = client.post(&login_url).json(&req_body).send().await?;

    let status = resp.status();
    let body = resp.text().await?;

    if !status.is_success() {
        return Err(format!("登录接口 HTTP 错误: {} - {}", status, body).into());
    }

    let parsed: LoginResponse =
        serde_json::from_str(&body).map_err(|e| format!("解析登录响应失败: {} - {}", e, body))?;

    if parsed.code != 200 {
        return Err(format!("登录失败: code={} message={}", parsed.code, parsed.message).into());
    }

    Ok(parsed.data)
}
