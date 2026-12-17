# Privacy

OpenSkopos is a free, non-commercial, open source project. This page says
which data the website openskopos.org and the public MCP server at
mcp.openskopos.org handle, and why.

The `skopos` command line tool, the Rust crates and the npm packages run on
your own computer. They send nothing to us.

## Who is responsible

The maintainer named in [GOVERNANCE.md](../GOVERNANCE.md) runs the website and
the MCP server as volunteer work. To ask about your data, open an
[issue](https://github.com/openskopos/openskopos/issues) that says only that
you have a privacy request. The maintainer then gives you a private way to
continue.

## The MCP server

When your agent calls a tool, the server gets the document text and the other
arguments of the call. It uses them only to answer that call. It keeps no
documents: a document is in the request and in the response only.

For each request, the server writes one line to its log:

- the time
- a hash of your IP address, made with a secret that changes every day, so
  the same address gives a different hash on the next day
- the first 80 characters of the user agent, and the name and version of the
  MCP client
- the protocol version, the method and the tool
- the sizes of the request and the response, the time it took and the outcome

The log never has the text of a document or of an error message, because an
error message can quote the document.

When the server has an unexpected error, it can send a report to an error
tracker: the kind of error, the place in the code, the version, the tool, and
the method and path of the request. A report has no IP address, no document
text, no error message and no request headers.

To keep the server usable for everyone, it counts requests for each IP address
in its memory for up to one day. The network that hosts the server also sees
your IP address, to deliver the request and to block floods of requests.

We use the log only to run the server, to protect it from abuse and to count
how much it is used.

## The website

- The website is a static site, delivered by a hosting service and a content
  delivery network. They process your IP address and the details of each
  request to deliver the pages, and they keep standard access logs.
- The pages load a cookieless analytics script. It counts visits and the pages
  people read, without cookies and without a profile of you. The content
  delivery network also reports requests from search engines and AI crawlers
  to the same analytics service.
- The browser tools at [/tools/](https://openskopos.org/tools/) run in your
  browser. Your documents stay there. The tools save their state in your
  browser's local storage and send it nowhere.

The website sets no cookies, has no accounts and shows no ads. We sell no
data. Only the services described on this page, which host the website and
the server and count visits, receive it.

## Legal basis and your rights

We process this data because we have a legitimate interest in running a free
service, keeping it safe and knowing how it is used (Article 6(1)(f) GDPR).

You can ask for access to your data, and for its correction, deletion or
restriction, and you can object to the processing. You can also complain to a
data protection authority. The logs hold only hashed IP addresses that change
every day, so in most cases we cannot find the records of one person.

## Changes

When this page changes, the new version is published here. Its history is in
the [repository](https://github.com/openskopos/openskopos/commits/main/docs/privacy.md).
