# Links with query parameters and ampersands

This page is a sample for the HTML end-to-end tests of the converter. It checks that addresses with query parameters keep every parameter, including the ones that follow an ampersand written as an entity in the source page.

The page belongs to a fictional archive of reports. Every address points at a reserved example domain, and the converter reads the file without fetching anything, so no request is ever made.

## One parameter

A search with a single parameter looks like this: [search for the word markdown](https://example.org/search?q=markdown). The parameter and its value are separated by an equals sign, and the whole query follows the question mark.

A page number is a parameter as well: [the second page of the report list](https://example.org/reports?page=2). The converter has to keep the question mark and the value exactly as they are written.

A link with an empty value is still a link: [a search with an empty query](https://example.org/search?q=). Nothing is added and nothing is removed.

## Several parameters

When an address carries more than one parameter, the parameters are joined with an ampersand. In the source page that ampersand is written as an entity, because a bare ampersand in an attribute is ambiguous:

*   [the report for December 2026](https://example.org/report?year=2026\&month=12).
*   [the same report as a file](https://example.org/report?year=2026\&month=12\&format=pdf).
*   [search results sorted by date](https://example.org/search?q=changelog\&sort=date).
*   [the same results in reverse order](https://example.org/search?q=changelog\&sort=date\&order=desc).

Each of these addresses has two or three parameters. The order of the parameters is part of the address, so the result has to keep the order as well.

## Parameters and fragments

An address can carry a query and a fragment at the same time. The fragment comes last and points at a place inside the page that the address opens:

The [summary of the December report](https://example.org/report?year=2026\&month=12#summary) is an example. Another one is the [list of results below the search box](https://example.org/search?q=changelog\&sort=date#results).

Both parts have to survive the conversion. The query is separated from the path by a question mark, the fragment is separated from everything before it by a hash sign, and the two never change places.

## Parameters in a form

A form that is submitted with the get method produces the same kind of address. The browser joins the fields with ampersands and appends them to the address of the form, so a page that is reached through a form looks exactly like the links above.

That is why bookmarks of such pages are fragile: a reader who changes one field in the address changes the result. The archive therefore publishes ready made addresses next to the form, so that a reader can bookmark the result without keeping the form.

## Values that need encoding

A value that contains a space or a special character is encoded in the address. The archive uses the encoded form in its links: [search for the words release notes](https://example.org/search?q=release%20notes). The percent sign and the two digits after it are part of the address and are kept as they are.

An encoded value is not decoded by the converter and not re-encoded either. Whatever stands in the source page stands in the result, which makes the comparison between the two files straightforward.

## What the result has to show

For every link on this page the result has to contain the label and the destination. The destination keeps the question mark, the parameters, the ampersands and the fragment, in the same order as in the source page.

The ampersand is the only character that is written differently in the source and in the result: in the source it is an entity, and in the result it is a plain ampersand, protected so that a Markdown reader does not mistake it for something else.

Nothing else on this page is special. The paragraphs exist to give the links some context, and the headings make the page readable when it is printed.

## Addresses used by the archive

*   [The report for January 2025](https://example.org/report?year=2025\&month=01).
*   [The report for February 2025](https://example.org/report?year=2025\&month=02).
*   [The report for March 2025](https://example.org/report?year=2025\&month=03).
*   [The first quarter of 2025](https://example.org/report?year=2025\&quarter=1).
*   [The first quarter as a file](https://example.org/report?year=2025\&quarter=1\&format=pdf).
*   [Search results for the year 2025](https://example.org/search?q=archive\&year=2025).
*   [The same results sorted by date](https://example.org/search?q=archive\&year=2025\&sort=date).
*   [The same results in reverse order](https://example.org/search?q=archive\&year=2025\&sort=date\&order=desc).

The list above repeats the shapes that the paragraphs describe, in a compact form. A reader who wants a bookmark copies an address from the list; a reader who wants to understand the shape reads the paragraphs.

## Addresses with a fragment

*   [The summary of the December report](https://example.org/report?year=2026\&month=12#summary).
*   [The tables of the December report](https://example.org/report?year=2026\&month=12#tables).
*   [The notes of the December report](https://example.org/report?year=2026\&month=12#notes).
*   [The results of the search](https://example.org/search?q=changelog\&sort=date#results).
*   [The next page of the same results](https://example.org/search?q=changelog\&sort=date#next).

A fragment is written after the query, never before it. An address that puts the hash sign in front of the question mark points at a place inside a page that is reached without the query, which is almost never what the author meant.

## How the addresses are written

Every address on this page uses the same order: the scheme, the host, the path, the query and the fragment. The order is not a style choice, it is the only order a browser understands.

The ampersands inside the query are written as entities in the source page. A reader who looks at the rendered page sees plain ampersands, and a reader who looks at the Markdown result sees the same plain ampersands, protected so that a Markdown tool does not read them as something else.

Nothing in the result is shortened, reordered or decoded. An address that is copied from the result and pasted into a browser opens the same page as the address in the source.

## Addresses with three parameters

*   [June 2024 as a file](https://example.org/report?year=2024\&month=06\&format=pdf).
*   [July 2024 as a file](https://example.org/report?year=2024\&month=07\&format=pdf).
*   [August 2024 as a page](https://example.org/report?year=2024\&month=08\&format=html).
*   [Notes sorted by date](https://example.org/search?q=notes\&sort=date\&order=asc).
*   [Notes sorted by title](https://example.org/search?q=notes\&sort=title\&order=asc).
*   [Notes sorted by title in reverse](https://example.org/search?q=notes\&sort=title\&order=desc).

Three parameters are enough for most of the addresses the archive publishes. A fourth parameter is rare and usually means that the address was built by a form rather than written by hand.

## Addresses that are easy to break

An address is easy to break when a parameter value contains a character that has a meaning of its own. A space, an ampersand or a hash sign inside a value has to be encoded, otherwise the address stops at the first of them.

The archive encodes such values when it builds the address, and it keeps the encoded form in the published link. The converter copies the address as it is written, encoded or not.

## Addresses of the search page

*   [Search for the word report](https://example.org/search?q=report).
*   [The second page of the same search](https://example.org/search?q=report\&page=2).
*   [The third page of the same search](https://example.org/search?q=report\&page=3).
*   [The same search sorted by date](https://example.org/search?q=report\&sort=date).
*   [The same search sorted by size](https://example.org/search?q=report\&sort=size).
*   [The same search in reverse order](https://example.org/search?q=report\&sort=size\&order=desc).
*   [The same search limited to one year](https://example.org/search?q=report\&year=2026).
*   [The same search limited to one month](https://example.org/search?q=report\&year=2026\&month=12).

The search page builds its addresses from the fields of a form, and the addresses above are the ones a reader can bookmark. Every parameter after the first one is joined with an ampersand.
