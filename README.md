<h1 align="center">Writage Pro 2 - Markdown and DOCX Converter on Windows 10/11</h1>

<p align="center"><i>Writage Pro 2 is a document conversion tool for Windows that moves files between Markdown and Microsoft Word's DOCX format in both directions. It is made by Writage and is aimed at technical writers, researchers, and students who draft in Markdown but still have to hand in or share Word documents.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6366f1?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Writage Pro 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://teamskyclient.github.io/writage-pro-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Writage Pro 2

Writage Pro 2 is a two-way Markdown and DOCX converter from the Writage project, with a Microsoft Word add-in as its centerpiece. Unlike generic online converters that strip formatting or force a one-way export, it keeps styles, tables, and images intact when moving between the two formats. And unlike editing Markdown only in a plain text editor, it lets you work inside Word while the file stays Markdown underneath.

The program was built for the common Windows situation where a writer prefers Markdown for drafting but collaborators, journals, or institutions insist on Word files. It handles `.md`, `.markdown`, and `.docx` files, plus the images those documents reference, and it sits alongside Word rather than replacing it, so your existing templates and ribbon tools remain where they are. A small standalone converter handles batch work when Word is not open.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| Network | Required once for activation | Stable connection for updates |
| Storage | 300 MB free space | 1 GB free space for document projects |
| Word | Microsoft Word 2016 or later | Microsoft Word 2019 or Microsoft 365 |

## What It Does

* Converts Markdown files into DOCX documents with headings, lists, links, and code blocks mapped to Word styles.
* Converts Word documents back into clean Markdown, preserving the structure of headings, tables, and inline formatting.
* Embeds and copies referenced images so that exported DOCX files stay self-contained when opened on another machine.
* Registers a Writage tab inside Microsoft Word, letting you open and save Markdown files from the normal File menu.
* Preserves Word styles and table layouts during round trips, so a document that goes out as DOCX and comes back as Markdown keeps its structure.
* Handles batch conversion of a folder of files through the standalone converter window.
* Exports footnotes, citations, and simple cross-references without flattening them into plain text.

## Why It's Useful

Suppose you draft everything in Markdown because it is fast and readable, but your supervisor wants a Word file with tracked changes available. Without a converter you either retype the document in Word or paste it in and lose all the heading levels and table formatting. Writage Pro 2 turns the finished Markdown into a DOCX that opens with the styles already applied, so the handover is one step.

The reverse case is just as common. Someone sends you a DOCX and you want to edit it in your Markdown workflow, or keep it in a Git repository alongside other plain text files. Converting by hand with an online tool usually mangles tables and drops image references. Here the Word file becomes Markdown with the structure intact, and the images come along to a folder beside it.

Researchers and technical writers also deal with long documents that carry figures, tables, and footnotes. Round-tripping those through a naive converter tends to break numbering and caption placement. Because Writage Pro 2 maps content to real Word styles rather than direct formatting, a document can go out to a journal as DOCX and come back for revision as Markdown without the layout falling apart.

## Getting Started

1. Download the Writage Pro 2 installer from the releases page and run it, accepting the default install location.
2. Launch Microsoft Word once after installation so the Writage tab registers in the ribbon.
3. Open the Writage tab and click Settings, then set the default Markdown flavor (CommonMark or GitHub) and the image folder used for exports.
4. Open any `.md` file through File > Open in Word, or use the standalone converter to point at a folder of documents.
5. Save the file as DOCX with File > Save As, then reopen it in a text editor to confirm the headings and tables came through.

## Common Tasks

**Convert a Markdown draft to DOCX.** Open the `.md` file in Word via the Writage tab, then use File > Save As and choose Word Document. The headings, lists, and images are mapped to Word styles during the save.

**Turn a received Word file into Markdown.** Open the DOCX in Word and choose File > Save As, selecting Markdown as the format in the Writage section of the dialog. Images are copied to the folder set in Settings.

**Batch convert a project folder.** Launch the standalone Writage converter, click Add Folder, choose the source directory, set the output format, and press Convert. Files are processed one at a time and failures are listed at the end.

**Fix a table that lost its borders.** Open Writage Settings, go to the DOCX export section, and enable the table style mapping option. Re-export the file and the tables pick up the Word table style instead of plain paragraphs.

## FAQ

### Does Writage Pro 2 work without Microsoft Word installed?

The Word add-in requires Word 2016 or later, but the standalone converter handles Markdown to DOCX and DOCX to Markdown on its own. Batch conversion and format mapping work without launching Word.

### Which Markdown flavor does the exporter target?

The Settings panel lets you pick between CommonMark and GitHub Flavored Markdown. GitHub mode adds table and task list support, while CommonMark keeps the output conservative for static site generators.

### Will my Word templates and custom styles survive a round trip?

Custom styles defined in your Word template are carried through when the document is exported to Markdown and back, provided the style names are not renamed in between. Very unusual direct formatting may simplify to the nearest mapped style.

### Can I keep the original DOCX when converting to Markdown?

Yes. The converter writes the Markdown file alongside the source by default and leaves the original untouched. You can change the output directory in Settings if you want converted files kept separate.

## Notes

Writage and Microsoft Word are trademarks of their respective owners. Writage Pro 2 is a commercial product of the Writage project, and this page is an independent description of its documented behavior on Windows 10 and 11.