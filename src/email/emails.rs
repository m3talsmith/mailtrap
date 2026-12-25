//! This module contains the data structures and methods for creating and sending emails
//! using the Mailtrap API.

use anyhow::{Error, Result, anyhow};
use reqwest::{Client, Method, Url};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{self, Display};

const DEFAULT_URL: &str = "https://send.api.mailtrap.io/";

/// Represents an email address with an optional name.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Address {
    /// The name associated with the email address.
    pub name: String,
    /// The email address itself.
    pub email: String,
}

impl Address {
    /// Creates a new empty `Address`.
    pub fn new() -> Self {
        Self {
            name: String::new(),
            email: String::new(),
        }
    }

    /// Converts the `Address` to a string representation.
    ///
    /// If the name is present, returns `"Name" <email@example.com>`.
    /// Otherwise, returns just the email address.
    pub fn to_string(&self) -> String {
        if self.name.is_empty() {
            return self.email.clone();
        }
        format!("\"{}\" <{}>", self.name, self.email)
    }

    /// Creates an `Address` from a string.
    ///
    /// The string can be in the format `"Name" <email@example.com>` or just `email@example.com`.
    pub fn from_string(address: String) -> Result<Self, Error> {
        if address.is_empty() {
            return Err(anyhow!("Empty address"));
        }
        if address.contains('<') {
            let parts = address.splitn(2, '<').collect::<Vec<&str>>();
            if parts.len() == 1 {
                return Ok(Self::new().email(&address));
            }
            let name = parts[0].trim().replace('"', "").to_string();
            let email = parts[1].trim().replace('>', "").to_string();
            return Ok(Self::new().name(&name).email(&email));
        }
        Ok(Self::new().email(&address))
    }

    /// Creates an `Address` from a string slice.
    pub fn from_str(address: &str) -> Result<Self, Error> {
        Self::from_string(address.to_string())
    }

    /// Sets the name field of the `Address`.
    pub fn name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }

    /// Sets the email field of the `Address`.
    pub fn email(mut self, email: &str) -> Self {
        self.email = email.to_string();
        self
    }
}

impl Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// Represents the content type of an email or attachment.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum ContentType {
    /// Plain text content.
    Plain,
    /// HTML content.
    Html,
}

impl ContentType {
    /// Creates a new `ContentType` from a string slice.
    ///
    /// Valid values are "text/plain" and "text/html".
    pub fn new(content_type: &str) -> Result<Self, Error> {
        match content_type {
            "text/plain" => Ok(Self::Plain),
            "text/html" => Ok(Self::Html),
            _ => Err(anyhow!("Invalid content type: {}", content_type)),
        }
    }

    /// Converts the `ContentType` to its string representation.
    pub fn to_string(&self) -> String {
        match self {
            Self::Plain => "text/plain".to_string(),
            Self::Html => "text/html".to_string(),
        }
    }

    /// Creates a new `ContentType` from a `String`.
    pub fn from_string(content_type: String) -> Result<Self, Error> {
        Self::new(&content_type.as_str())
    }

    /// Creates a new `ContentType` from a string slice.
    pub fn from_str(content_type: &str) -> Result<Self, Error> {
        Self::new(content_type)
    }
}

impl Display for ContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// Represents the disposition of an attachment.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum Disposition {
    /// Attachment disposition.
    Attachment,
    /// Inline disposition.
    Inline,
}

impl Disposition {
    /// Creates a new `Disposition` from a string slice.
    ///
    /// Valid values are "attachment" and "inline".
    pub fn new(disposition: &str) -> Result<Self, Error> {
        match disposition {
            "attachment" => Ok(Self::Attachment),
            "inline" => Ok(Self::Inline),
            _ => Err(anyhow!("Invalid disposition: {}", disposition)),
        }
    }

    /// Converts the `Disposition` to its string representation.
    pub fn to_string(&self) -> String {
        match self {
            Self::Attachment => "attachment".to_string(),
            Self::Inline => "inline".to_string(),
        }
    }

    /// Creates a new `Disposition` from a `String`.
    pub fn from_string(disposition: String) -> Result<Self, Error> {
        Self::new(&disposition.as_str())
    }

    /// Creates a new `Disposition` from a string slice.
    pub fn from_str(disposition: &str) -> Result<Self, Error> {
        Self::new(disposition)
    }
}

impl Display for Disposition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// Represents an email attachment.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Attachment {
    /// The content of the attachment
    pub content: Vec<u8>,
    /// The content type of the attachment
    pub content_type: ContentType,
    /// The filename of the attachment
    pub filename: String,
    /// The disposition of the attachment
    pub disposition: Disposition,
    /// The content id of the attachment. Used for inline attachments.
    pub content_id: Option<Vec<u8>>,
}

impl Attachment {
    /// Creates a new empty `Attachment` with default values.
    ///
    /// Defaults:
    /// - `content_type`: `ContentType::Plain`
    /// - `disposition`: `Disposition::Attachment`
    pub fn new() -> Self {
        Self {
            content: Vec::new(),
            content_type: ContentType::new("text/plain").unwrap(),
            filename: String::new(),
            disposition: Disposition::new("attachment").unwrap(),
            content_id: None,
        }
    }

    /// Sets the content of the attachment.
    pub fn content(mut self, content: Vec<u8>) -> Self {
        self.content = content;
        self
    }

    /// Sets the content type of the attachment.
    pub fn content_type(mut self, content_type: ContentType) -> Self {
        self.content_type = content_type;
        self
    }

    /// Sets the filename of the attachment.
    pub fn filename(mut self, filename: &str) -> Self {
        self.filename = filename.to_string();
        self
    }

    /// Sets the disposition of the attachment.
    pub fn disposition(mut self, disposition: Disposition) -> Self {
        self.disposition = disposition;
        self
    }

    /// Sets the content ID of the attachment (for inline attachments).
    pub fn content_id(mut self, content_id: Option<Vec<u8>>) -> Self {
        self.content_id = content_id;
        self
    }
}

/// Represents an email header key-value pair.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Header {
    pub key: String,
    pub value: String,
}

impl Header {
    /// Creates a new empty `Header`.
    pub fn new() -> Self {
        Self {
            key: String::new(),
            value: String::new(),
        }
    }

    /// Creates a `Header` from a string in "Key: Value" format.
    pub fn from_string(header: String) -> Result<Self, Error> {
        if header.is_empty() {
            return Err(anyhow!("Empty header"));
        }
        if !header.contains(':') {
            return Err(anyhow!("Invalid header: {}", header));
        }
        let parts = header.splitn(2, ':').collect::<Vec<&str>>();
        if parts.len() == 1 {
            return Err(anyhow!("Invalid header: {}", header));
        }
        let key = parts[0].trim().to_string();
        let value = parts[1].trim().to_string();
        Ok(Self::new().key(&key).value(&value))
    }

    /// Creates a `Header` from a string slice in "Key: Value" format.
    pub fn from_str(header: &str) -> Result<Self, Error> {
        Self::from_string(header.to_string())
    }

    /// Sets the key of the header.
    pub fn key(mut self, key: &str) -> Self {
        self.key = key.to_string();
        self
    }

    /// Sets the value of the header.
    pub fn value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self
    }
}

impl Display for Header {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.key, self.value)
    }
}

/// Represents an email message with all its components.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Email {
    pub from: Address,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub bcc: Vec<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Address>,
    pub attachments: Vec<Attachment>,
    pub headers: HashMap<String, Header>,
    pub subject: String,
    pub html: String,
    pub text: String,
    pub category: String,
}

impl Email {
    /// Creates a new empty `Email`.
    pub fn new() -> Self {
        Self {
            from: Address::new(),
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            reply_to: None,
            attachments: Vec::new(),
            headers: HashMap::new(),
            subject: String::new(),
            html: String::new(),
            text: String::new(),
            category: String::new(),
        }
    }

    /// Sets the sender address.
    pub fn from(mut self, from: &str) -> Self {
        self.from = Address::from_str(from).unwrap();
        self
    }

    /// Adds multiple recipients.
    pub fn tos(mut self, tos: Vec<&str>) -> Self {
        for to in tos {
            self.to.push(Address::from_str(to).unwrap());
        }
        self
    }

    /// Adds the recipient.
    pub fn to(mut self, to: &str) -> Self {
        self.to.push(Address::from_str(to).unwrap());
        self
    }

    /// Adds multiple CC recipients.
    pub fn ccs(mut self, ccs: Vec<&str>) -> Self {
        for cc in ccs {
            self.cc.push(Address::from_str(cc).unwrap());
        }
        self
    }

    /// Adds a CC recipient.
    pub fn cc(mut self, cc: &str) -> Self {
        self.cc.push(Address::from_str(cc).unwrap());
        self
    }

    /// Adds multiple BCC recipients.
    pub fn bccs(mut self, bccs: Vec<&str>) -> Self {
        for bcc in bccs {
            self.bcc.push(Address::from_str(bcc).unwrap());
        }
        self
    }

    /// Adds a BCC recipient.
    pub fn bcc(mut self, bcc: &str) -> Self {
        self.bcc.push(Address::from_str(bcc).unwrap());
        self
    }

    /// Sets the Reply-To address.
    pub fn reply_to(mut self, reply_to: &str) -> Self {
        self.reply_to = Some(Address::from_str(reply_to).unwrap());
        self
    }

    /// Sets the attachments for the email.
    pub fn attachments(mut self, attachments: Vec<Attachment>) -> Self {
        self.attachments = attachments;
        self
    }

    /// Sets multiple headers from a vector.
    pub fn headers(mut self, headers: Vec<Header>) -> Self {
        for header in headers {
            self.headers.insert(header.key.clone(), header);
        }
        self
    }

    /// Adds a single header.
    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers
            .insert(key.to_string(), Header::new().key(key).value(value));
        self
    }

    /// Sets the subject of the email.
    pub fn subject(mut self, subject: &str) -> Self {
        self.subject = subject.to_string();
        self
    }

    /// Sets the HTML content of the email.
    pub fn html(mut self, html: &str) -> Self {
        self.html = html.to_string();
        self
    }

    /// Sets the plain text content of the email.
    pub fn text(mut self, text: &str) -> Self {
        self.text = text.to_string();
        self
    }

    /// Sets the category of the email.
    pub fn category(mut self, category: &str) -> Self {
        self.category = category.to_string();
        self
    }

    /// Sends the email using the Mailtrap API.
    ///
    /// # Arguments
    ///
    /// * `url` - Optional base URL of the Mailtrap API (e.g., `"https://send.api.mailtrap.io/"`). If not provided, the default URL will be used.
    /// * `api_key` - Optional API Token for authentication.
    /// * `bearer_token` - Optional Bearer Token for authentication.
    ///
    /// One of `api_key` or `bearer_token` must be provided.
    ///
    /// # Returns
    ///
    /// Returns `Ok(true)` if the email was sent successfully, or an `Error` if validation failed or the API returned an error.
    pub async fn send(
        &self,
        url: Option<&str>,
        api_key: Option<&str>,
        bearer_token: Option<&str>,
    ) -> Result<bool, Error> {
        let url = match url {
            Some(url) => {
                if url.is_empty() {
                    return Err(anyhow!("URL is empty"));
                }

                let url = match Url::parse(url) {
                    Ok(url) => url,
                    Err(e) => return Err(anyhow!("Invalid URL: {}", e)),
                };
                url
            }
            None => {
                let url = match Url::parse(DEFAULT_URL) {
                    Ok(url) => url,
                    Err(e) => return Err(anyhow!("Invalid URL: {}", e)),
                };
                url
            }
        };

        if api_key.is_none() && bearer_token.is_none() {
            return Err(anyhow!("API key or bearer token is required"));
        }

        if api_key.is_some_and(|key| key.is_empty()) {
            return Err(anyhow!("API key is empty"));
        }

        if bearer_token.is_some_and(|token| token.is_empty()) {
            return Err(anyhow!("Bearer token is empty"));
        }

        if self.to.is_empty() || self.to.iter().any(|a| a.email.is_empty()) {
            return Err(anyhow!("To email is empty"));
        }

        if self.from.email.is_empty() {
            return Err(anyhow!("From email is empty"));
        }

        if self.subject.is_empty() {
            return Err(anyhow!("Subject is empty"));
        }

        if self.text.is_empty() && self.html.is_empty() {
            return Err(anyhow!("Text or HTML is empty"));
        }

        let client = Client::new();
        let mut request = client.request(Method::POST, format!("{}api/send", url));

        if api_key.is_some() {
            request = request.header("Api-Token", api_key.unwrap());
        }

        if bearer_token.is_some() {
            request = request.header("Authorization", format!("Bearer {}", bearer_token.unwrap()));
        }

        let response = match request.json(&self).send().await {
            Ok(response) => response,
            Err(e) => return Err(anyhow!("Failed to send email: {}", e)),
        };

        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| anyhow!("Failed to read response: {}", e))?;

        let body: EmailResponse = match serde_json::from_str(&text) {
            Ok(body) => body,
            Err(_) if !status.is_success() => {
                return Err(anyhow!("Failed to send email: {} {}", status, text));
            }
            Err(e) => return Err(anyhow!("Failed to parse response: {} (body: {})", e, text)),
        };

        if !status.is_success() {
            return Err(anyhow!("Failed to send email: {}", body.errors.join(": ")));
        }

        Ok(body.success)
    }
}

/// Represents the response from the Mailtrap API.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct EmailResponse {
    /// Indicates if the operation was successful.
    pub success: bool,
    /// IDs of the sent messages (present on success).
    #[serde(default)]
    pub message_ids: Vec<String>,
    /// Error messages (present on failure).
    #[serde(default)]
    pub errors: Vec<String>,
}

/// Represents a request for a single email within a batch.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct BatchEmailRequest {
    pub from: Address,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub bcc: Vec<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Address>,
    pub subject: String,
    pub html: String,
    pub text: String,
    pub attachments: Vec<Attachment>,
    pub headers: HashMap<String, Header>,
    pub category: String,
    pub custom_variables: HashMap<String, String>,
    pub template_uuid: String,
    pub template_variables: HashMap<String, String>,
}

impl BatchEmailRequest {
    /// Creates a new empty `BatchEmailRequest`.
    pub fn new() -> Self {
        Self {
            from: Address::new(),
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            reply_to: None,
            subject: String::new(),
            html: String::new(),
            text: String::new(),
            attachments: Vec::new(),
            headers: HashMap::new(),
            category: String::new(),
            custom_variables: HashMap::new(),
            template_uuid: String::new(),
            template_variables: HashMap::new(),
        }
    }

    /// Sets the sender address for this request.
    pub fn from(mut self, from: &str) -> Self {
        self.from = Address::from_str(from).unwrap();
        self
    }

    /// Adds multiple recipients for this request.
    pub fn tos(mut self, tos: Vec<&str>) -> Self {
        for to in tos {
            self.to.push(Address::from_str(to).unwrap());
        }
        self
    }

    /// Adds the recipient address for this request.
    pub fn to(mut self, to: &str) -> Self {
        self.to.push(Address::from_str(to).unwrap());
        self
    }

    /// Adds multiple CC recipients.
    pub fn ccs(mut self, ccs: Vec<&str>) -> Self {
        for cc in ccs {
            self.cc.push(Address::from_str(cc).unwrap());
        }
        self
    }

    /// Adds a single CC recipient.
    pub fn cc(mut self, cc: &str) -> Self {
        self.cc.push(Address::from_str(cc).unwrap());
        self
    }

    /// Adds multiple BCC recipients.
    pub fn bccs(mut self, bccs: Vec<&str>) -> Self {
        for bcc in bccs {
            self.bcc.push(Address::from_str(bcc).unwrap());
        }
        self
    }

    /// Adds a single BCC recipient.
    pub fn bcc(mut self, bcc: &str) -> Self {
        self.bcc.push(Address::from_str(bcc).unwrap());
        self
    }

    /// Sets the Reply-To address.
    pub fn reply_to(mut self, reply_to: &str) -> Self {
        self.reply_to = Some(Address::from_str(reply_to).unwrap());
        self
    }

    /// Sets the subject of the email.
    pub fn subject(mut self, subject: &str) -> Self {
        self.subject = subject.to_string();
        self
    }

    /// Sets the HTML content of the email.
    pub fn html(mut self, html: &str) -> Self {
        self.html = html.to_string();
        self
    }

    /// Sets the plain text content of the email.
    pub fn text(mut self, text: &str) -> Self {
        self.text = text.to_string();
        self
    }

    /// Sets the attachments for the email.
    pub fn attachments(mut self, attachments: Vec<Attachment>) -> Self {
        self.attachments = attachments;
        self
    }

    /// Adds a single attachment.
    pub fn attachment(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// Sets multiple headers.
    pub fn headers(mut self, headers: Vec<Header>) -> Self {
        for header in headers {
            self.headers.insert(header.key.clone(), header);
        }
        self
    }

    /// Adds a single header.
    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers
            .insert(key.to_string(), Header::new().key(key).value(value));
        self
    }

    /// Sets the category of the email.
    pub fn category(mut self, category: &str) -> Self {
        self.category = category.to_string();
        self
    }

    /// Sets custom variables for the email.
    pub fn custom_variables(mut self, custom_variables: Vec<(&str, &str)>) -> Self {
        for (key, value) in custom_variables {
            self.custom_variables
                .insert(key.to_string(), value.to_string().to_string());
        }
        self
    }

    /// Adds a single custom variable.
    pub fn custom_variable(mut self, key: &str, value: &str) -> Self {
        self.custom_variables
            .insert(key.to_string(), value.to_string());
        self
    }

    /// Sets the template UUID to use.
    pub fn template_uuid(mut self, template_uuid: &str) -> Self {
        self.template_uuid = template_uuid.to_string();
        self
    }

    /// Sets template variables.
    pub fn template_variables(mut self, template_variables: Vec<(&str, &str)>) -> Self {
        for (key, value) in template_variables {
            self.template_variables
                .insert(key.to_string(), value.to_string().to_string());
        }
        self
    }

    /// Adds a single template variable.
    pub fn template_variable(mut self, key: &str, value: &str) -> Self {
        self.template_variables
            .insert(key.to_string(), value.to_string());
        self
    }
}

/// Represents a batch of emails to be sent.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct BatchEmail {
    pub from: Address,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Address>,
    pub subject: String,
    pub html: String,
    pub text: String,
    pub attachments: Vec<Attachment>,
    pub headers: HashMap<String, Header>,
    pub category: String,
    pub custom_variables: HashMap<String, String>,
    pub template_uuid: String,
    pub template_variables: HashMap<String, String>,
    pub requests: Vec<BatchEmailRequest>,
}

impl BatchEmail {
    /// Creates a new empty `BatchEmail`.
    pub fn new() -> Self {
        Self {
            from: Address::new(),
            reply_to: None,
            subject: String::new(),
            html: String::new(),
            text: String::new(),
            attachments: Vec::new(),
            headers: HashMap::new(),
            category: String::new(),
            custom_variables: HashMap::new(),
            template_uuid: String::new(),
            template_variables: HashMap::new(),
            requests: Vec::new(),
        }
    }

    /// Sets the sender address for the batch.
    pub fn from(mut self, from: &str) -> Self {
        self.from = Address::from_str(from).unwrap();
        self
    }

    /// Sets the Reply-To address for the batch.
    pub fn reply_to(mut self, reply_to: &str) -> Self {
        self.reply_to = Some(Address::from_str(reply_to).unwrap());
        self
    }

    /// Sets the subject for the batch.
    pub fn subject(mut self, subject: &str) -> Self {
        self.subject = subject.to_string();
        self
    }

    /// Sets the HTML content for the batch.
    pub fn html(mut self, html: &str) -> Self {
        self.html = html.to_string();
        self
    }

    /// Sets the plain text content for the batch.
    pub fn text(mut self, text: &str) -> Self {
        self.text = text.to_string();
        self
    }

    /// Sets the attachments for the batch.
    pub fn attachments(mut self, attachments: Vec<Attachment>) -> Self {
        self.attachments = attachments;
        self
    }

    /// Adds a single attachment to the batch.
    pub fn attachment(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// Sets multiple headers for the batch.
    pub fn headers(mut self, headers: Vec<Header>) -> Self {
        for header in headers {
            self.headers.insert(header.key.clone(), header);
        }
        self
    }

    /// Adds a single header to the batch.
    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers
            .insert(key.to_string(), Header::new().key(key).value(value));
        self
    }

    /// Sets the category for the batch.
    pub fn category(mut self, category: &str) -> Self {
        self.category = category.to_string();
        self
    }

    /// Sets custom variables for the batch.
    pub fn custom_variables(mut self, custom_variables: Vec<(&str, &str)>) -> Self {
        for (key, value) in custom_variables {
            self.custom_variables
                .insert(key.to_string(), value.to_string().to_string());
        }
        self
    }

    /// Adds a single custom variable to the batch.
    pub fn custom_variable(mut self, key: &str, value: &str) -> Self {
        self.custom_variables
            .insert(key.to_string(), value.to_string());
        self
    }

    /// Sets the template UUID for the batch.
    pub fn template_uuid(mut self, template_uuid: &str) -> Self {
        self.template_uuid = template_uuid.to_string();
        self
    }

    /// Sets template variables for the batch.
    pub fn template_variables(mut self, template_variables: Vec<(&str, &str)>) -> Self {
        for (key, value) in template_variables {
            self.template_variables
                .insert(key.to_string(), value.to_string().to_string());
        }
        self
    }

    /// Adds a single template variable to the batch.
    pub fn template_variable(mut self, key: &str, value: &str) -> Self {
        self.template_variables
            .insert(key.to_string(), value.to_string());
        self
    }

    /// Sets the requests for the batch.
    pub fn requests(mut self, requests: Vec<BatchEmailRequest>) -> Self {
        self.requests = requests;
        self
    }

    /// Adds a single request to the batch.
    pub fn request(mut self, request: BatchEmailRequest) -> Self {
        self.requests.push(request);
        self
    }

    /// Sends the batch email using the Mailtrap API.
    ///
    /// # Arguments
    ///
    /// * `url` - Optional base URL of the Mailtrap API.
    /// * `api_key` - Optional API Token for authentication.
    /// * `bearer_token` - Optional Bearer Token for authentication.
    ///
    /// One of `api_key` or `bearer_token` must be provided.
    ///
    /// # Returns
    ///
    /// Returns `Ok(true)` if the batch was sent successfully, or an `Error` if validation failed or the API returned an error.
    pub async fn send(
        &self,
        url: Option<&str>,
        api_key: Option<&str>,
        bearer_token: Option<&str>,
    ) -> Result<bool, Error> {
        let url = match url {
            Some(url) => {
                if url.is_empty() {
                    return Err(anyhow!("URL is empty"));
                }

                let url = match Url::parse(url) {
                    Ok(url) => url,
                    Err(e) => return Err(anyhow!("Invalid URL: {}", e)),
                };
                url
            }
            None => {
                let url = match Url::parse(DEFAULT_URL) {
                    Ok(url) => url,
                    Err(e) => return Err(anyhow!("Invalid URL: {}", e)),
                };
                url
            }
        };

        if api_key.is_none() && bearer_token.is_none() {
            return Err(anyhow!("API key or bearer token is required"));
        }

        if api_key.is_some_and(|key| key.is_empty()) {
            return Err(anyhow!("API key is empty"));
        }

        if bearer_token.is_some_and(|token| token.is_empty()) {
            return Err(anyhow!("Bearer token is empty"));
        }

        if self.from.email.is_empty() {
            return Err(anyhow!("From email is empty"));
        }

        if self.reply_to.as_ref().is_some_and(|a| a.email.is_empty()) {
            return Err(anyhow!("Reply-To email is empty"));
        }

        if self.subject.is_empty() {
            return Err(anyhow!("Subject is empty"));
        }

        if self.text.is_empty() && self.html.is_empty() {
            return Err(anyhow!("Text or HTML is empty"));
        }

        if self.category.is_empty() {
            return Err(anyhow!("Category is empty"));
        }

        if self.template_uuid.is_empty() {
            return Err(anyhow!("Template UUID is empty"));
        }

        if self.requests.is_empty() {
            return Err(anyhow!("Requests are empty"));
        }

        for request in &self.requests {
            if request.from.email.is_empty() {
                return Err(anyhow!("Request from email is empty"));
            }
            if request.to.is_empty() || request.to.iter().any(|a| a.email.is_empty()) {
                return Err(anyhow!("Request to email is empty"));
            }
            if request
                .reply_to
                .as_ref()
                .is_some_and(|a| a.email.is_empty())
            {
                return Err(anyhow!("Request reply-to email is empty"));
            }
            if request.subject.is_empty() {
                return Err(anyhow!("Request subject is empty"));
            }
            if request.text.is_empty() && request.html.is_empty() {
                return Err(anyhow!("Request text or HTML is empty"));
            }
            if request.category.is_empty() {
                return Err(anyhow!("Request category is empty"));
            }
            if request.template_uuid.is_empty() {
                return Err(anyhow!("Request template UUID is empty"));
            }
        }

        let client = Client::new();
        let mut request = client.request(Method::POST, format!("{}api/batch", url));

        if api_key.is_some() {
            request = request.header("Api-Token", api_key.unwrap());
        }

        if bearer_token.is_some() {
            request = request.header("Authorization", format!("Bearer {}", bearer_token.unwrap()));
        }

        let response = match request.json(&self).send().await {
            Ok(response) => response,
            Err(e) => return Err(anyhow!("Failed to send batch email: {}", e)),
        };

        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| anyhow!("Failed to read response: {}", e))?;

        let body: BatchEmailResponse = match serde_json::from_str(&text) {
            Ok(body) => body,
            Err(_) if !status.is_success() => {
                return Err(anyhow!("Failed to send batch email: {} {}", status, text));
            }
            Err(e) => return Err(anyhow!("Failed to parse response: {} (body: {})", e, text)),
        };

        if !status.is_success() {
            return Err(anyhow!(
                "Failed to send batch email: {}",
                body.errors.join(": ")
            ));
        }

        Ok(body.success)
    }
}

/// Represents the response for a single email in a batch.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct BatchEmailInnerResponse {
    /// Indicates if the operation was successful.
    pub success: bool,
    /// List of message IDs.
    #[serde(default)]
    pub message_ids: Vec<String>,
    /// List of error messages, if any.
    #[serde(default)]
    pub errors: Vec<String>,
}

impl BatchEmailInnerResponse {
    /// Creates a new empty `BatchEmailInnerResponse`.
    pub fn new() -> Self {
        Self {
            success: false,
            message_ids: Vec::new(),
            errors: Vec::new(),
        }
    }
}

/// Represents the response from the Mailtrap API for a batch email request.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct BatchEmailResponse {
    /// Indicates if the overall operation was successful.
    pub success: bool,
    /// List of responses for each email in the batch.
    #[serde(default)]
    pub responses: Vec<BatchEmailInnerResponse>,
    /// List of global error messages, if any.
    #[serde(default)]
    pub errors: Vec<String>,
}

impl BatchEmailResponse {
    /// Creates a new empty `BatchEmailResponse`.
    pub fn new() -> Self {
        Self {
            success: false,
            responses: Vec::new(),
            errors: Vec::new(),
        }
    }
}
