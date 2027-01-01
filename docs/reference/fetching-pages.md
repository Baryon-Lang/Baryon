# Fetching pages and files: `urllib.request`

`urlopen` asks a web server for a page or a file, over HTTP or HTTPS, with Python's names (roadmap
3.30.6):

```python
from urllib.error import HTTPError, URLError
from urllib.request import urlopen


def main() -> Raises[None, ValueError]:
    try:
        with urlopen("https://example.org/stars.csv", timeout=10) as response:
            text = response.read().decode()
        print(len(text.splitlines()), "lines")
    except HTTPError as error:
        print(error)            # HTTP Error 404: Not Found
    except URLError as error:
        print(error.reason)     # timed out
```

**Over HTTPS the server must prove who it is.** Its certificate must come from an authority that
your system trusts, be valid today and name the host you asked for. Nothing is sent before that has
held, and there is no way to switch it off.

Give a `timeout`. Without one a silent server is waited for as long as the system allows, as in
Python.

## Asking

`urlopen(url, data=None, timeout=None, *, max_bytes=None)`

| Argument | Meaning |
| --- | --- |
| `url` | An address that begins with `http://` or `https://`, or a `Request` |
| `data` | Bytes to send, as a form is sent: `urlencode({"name": "M 31"}).encode()`, with `urlencode` of [`urllib.parse`](python-modules.md#urllibparse) |
| `timeout` | The longest wait in seconds, for the connection and then for each part of the answer, so a server that sends a little at a time may take longer in all. Looking up the name of the host has the system's own limit |
| `max_bytes` | The largest page to take; a larger one is a `URLError`. Python has no such argument |

A `Request` holds what an address cannot say:

```python
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen


def main() -> Raises[None, HTTPError | URLError]:
    question = Request("https://example.org/stars", headers={"Accept": "text/csv"})
    question.add_header("Authorization", "Bearer 1234")
    with urlopen(question, timeout=10) as response:
        print(response.status, response.headers.get_content_type())
```

`Request(url, data=None, headers={}, method=None)` asks by `GET`, or by `POST` when it has data;
`method="HEAD"`, `"PUT"`, `"DELETE"` and others say it outright.

## The answer

`urlopen` comes back when the headers are there. The page follows as you read it.

| Name | What it gives |
| --- | --- |
| `read()`, `read(n)` | The rest of the page, or its next `n` bytes, as an `Array[u8, 1]`; empty at the end. `.decode()` makes a `str` of UTF-8 |
| `status`, `reason` | `200` and `"OK"` |
| `url` | The address of the page, after any redirects |
| `headers` | `headers["Content-Type"]` is the text or `None`; also `get`, `get_all`, `items`, `get_content_type()` and `get_content_charset()` |
| `getheader(name)`, `getheader(name, default)`, `getheaders()`, `geturl()`, `getcode()` | The same by Python's older names |
| `close()` | Ends the connection; `with` does it for you |

A file is saved by its bytes:

```python
from urllib.error import HTTPError, URLError
from urllib.request import urlopen


def main() -> Raises[None, HTTPError | URLError | OSError]:
    with urlopen("https://example.org/survey.fits", timeout=30) as response:
        response.read().tofile("survey.fits")
```

It is in memory on the way. `read(n)` in a loop goes through a page larger than memory, but Baryon
cannot yet write a file of bytes in parts.

## When it fails

| Error | When |
| --- | --- |
| `HTTPError` | The server answered, and not with success. `code`, `reason`, `headers` and `url` say how, and `read()` gives the first 1 MiB of the page that came with it |
| `URLError` | Everything else; `reason` is the text that says what |

| `reason` | What to do |
| --- | --- |
| `Name or service not known` | Check the host's name, and that the computer is online |
| `[Errno 111] Connection refused` | No server listens at that port |
| `timed out` | Try again later, or give a longer `timeout` |
| `certificate verify failed: certificate has expired` | The server's fault, or your computer's clock is wrong |
| `certificate verify failed: Hostname mismatch, certificate is not valid for 'x'` | The certificate belongs to another host; check the address |
| `certificate verify failed: self-signed certificate`, `... unable to get local issuer certificate` | No authority that your system trusts vouches for the server. For a server of your own, name the file of its authority in the variable `SSL_CERT_FILE` of the environment |
| `HTTPS needs OpenSSL 3, which this system does not have; ...` | Install the package that it names. Only HTTPS needs it: a program starts, and fetches over HTTP, without it |
| `HTTPS is not built for this system yet, only for Linux` | On a Mac, run `curl` with [`subprocess.run`](subprocess.md) (roadmap 3.30.7) |
| `the page is not whole: ...`, `the server ended the connection without saying so` | The connection broke; fetch it again |

Encryption is the work of the system's own OpenSSL 3
([decision 0060](../decisions/0060-tls-from-the-operating-system.md)), opened at the first
encrypted connection, so its repairs reach your programs with the system's updates.

## Redirects and proxies

Up to ten redirects are followed, as in Python: after 301, 302 and 303 the page is asked for by
`GET`, and 307 and 308 are followed for a question without data. A redirect may also lead from
`https://` to `http://`, where nothing is encrypted: `response.url` says where the page came from.

The environment names a proxy as for Python and `curl`: `http_proxy` and `https_proxy`, such as
`http://proxy.example.org:3128`, and in `no_proxy` the hosts that are reached directly, with commas
between them. HTTPS stays encrypted all the way through a proxy.

## Differences from Python

- **Every failure to fetch is a `URLError`.** Python has `ValueError` for an address that is none,
  `TimeoutError` for a silent server and `http.client.IncompleteRead` for a page cut short. Baryon
  has no inheritance, so `except URLError` does not catch an `HTTPError`: name both.
- **A password stays where it was sent.** When a redirect leads to another host, the headers
  `Authorization` and `Cookie` are left out. Python sends them on.
- **Only the certificate's list of names counts**, and a page over HTTPS that ends without the
  server saying so is an error. Python takes a name from the certificate's title too, and takes
  such a page as whole.
- `Request.headers` keeps names as you wrote them; Python writes them with one capital.
- `file:`, `ftp:` and `data:` addresses, `urlretrieve`, `build_opener`, cookies that are kept and
  `response.readline()` are not here. A proxy is reached over `http://` only.
