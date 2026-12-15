//! The HTTP client gpui loads remote images through.

use futures::future::BoxFuture;
use futures::{AsyncReadExt as _, FutureExt as _};
use gpui_kit::http_client::http::HeaderValue;
use gpui_kit::http_client::{
  self, AsyncBody, HttpClient, Inner, RedirectPolicy, RequestTimeout, Response, Url,
};
use reqwest::redirect;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::task::AbortHandle;

/// Fetches gpui's image requests with reqwest, on a tokio runtime of its
/// own since gpui's executor is not tokio.
pub struct ImageClient {
  following: reqwest::Client,
  direct: reqwest::Client,
  user_agent: HeaderValue,
  runtime: Runtime,
}

impl ImageClient {
  /// A client that names itself `user_agent`. Errors when `user_agent` is
  /// not a valid header value or the TLS backend or runtime fails to start.
  pub fn new(user_agent: &str) -> gpui_kit::Result<Self> {
    let user_agent = HeaderValue::from_str(user_agent)?;
    let builder = || {
      reqwest::Client::builder()
        .user_agent(user_agent.clone())
        .connect_timeout(Duration::from_secs(10))
    };
    let following = builder().build()?;
    let direct = builder().redirect(redirect::Policy::none()).build()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
      .worker_threads(1)
      .thread_name("rivet-images")
      .enable_all()
      .build()?;

    Ok(Self {
      following,
      direct,
      user_agent,
      runtime,
    })
  }
}

impl HttpClient for ImageClient {
  fn user_agent(&self) -> Option<&HeaderValue> {
    Some(&self.user_agent)
  }

  fn proxy(&self) -> Option<&Url> {
    None
  }

  /// Sends `request`, following redirects (reqwest's limit of 10) unless it
  /// asks for `RedirectPolicy::NoFollow`. Bodies are read whole, both ways.
  fn send(
    &self,
    request: http_client::Request<AsyncBody>,
  ) -> BoxFuture<'static, gpui_kit::Result<Response<AsyncBody>>> {
    let (parts, body) = request.into_parts();
    let client = match parts.extensions.get::<RedirectPolicy>() {
      Some(RedirectPolicy::NoFollow) => &self.direct,
      _ => &self.following,
    };
    let mut outgoing = client
      .request(parts.method, parts.uri.to_string())
      .headers(parts.headers);

    if let Some(RequestTimeout(timeout)) = parts.extensions.get::<RequestTimeout>() {
      outgoing = outgoing.timeout(*timeout);
    }

    let handle = self.runtime.handle().clone();

    async move {
      let outgoing = outgoing.body(read_whole(body).await?);
      let fetching = handle.spawn(fetch(outgoing));
      let _abort = AbortOnDrop(fetching.abort_handle());

      fetching.await?
    }
    .boxed()
  }
}

/// Sends `outgoing` and reads the whole response. Runs on the client's
/// tokio runtime, which reqwest needs.
async fn fetch(outgoing: reqwest::RequestBuilder) -> gpui_kit::Result<Response<AsyncBody>> {
  let response = outgoing.send().await?;
  let status = response.status();
  let version = response.version();
  let headers = response.headers().clone();
  let mut answer = Response::new(AsyncBody::from(response.bytes().await?));

  *answer.status_mut() = status;
  *answer.version_mut() = version;
  *answer.headers_mut() = headers;

  Ok(answer)
}

/// Reads `body` into memory, the shape reqwest sends without its `stream`
/// feature.
async fn read_whole(body: AsyncBody) -> std::io::Result<reqwest::Body> {
  match body.0 {
    Inner::Empty => Ok(reqwest::Body::default()),
    Inner::Bytes(cursor) => Ok(cursor.into_inner().into()),
    Inner::AsyncReader(mut reader) => {
      let mut bytes = Vec::new();

      reader.read_to_end(&mut bytes).await?;

      Ok(bytes.into())
    }
  }
}

/// Cancels a fetch when gpui drops the future waiting on it.
struct AbortOnDrop(AbortHandle);

impl Drop for AbortOnDrop {
  fn drop(&mut self) {
    self.0.abort();
  }
}
