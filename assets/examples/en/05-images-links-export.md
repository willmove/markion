# Images, links, and export

This guide uses an image bundled with Markion. Copy the complete examples folder to practice working with local resources. [Back to the index](README.md)

## Local images and alt text

![Markion logo bundled with the examples](../images/markion.png "Local image example")

The path `../images/markion.png` starts from this Markdown file's directory, goes up to `examples`, and opens the image under `images`. Write alt text that describes the image when it cannot be displayed.

Edit the alt text and image title. In Visual Edit, try the image size or alignment controls. Insert another local image and compare the paths in Source.

## Move a document with its images

```text
examples/
  en/
    05-images-links-export.md
  images/
    markion.png
```

Keep the two folders side by side when copying the guide. If you use Save As to move only the Markdown file, copy the image separately and update the relative path as needed.

Depending on your image resource settings, Markion can keep, copy, download, or upload images. When sharing offline, include the local files your reader needs.

## Relative and reference-style links

The [daily note](10-daily-note.md) and [meeting notes](11-meeting-notes.md) use same-folder links. The [project plan][plan] uses a reference-style link, which lets you reuse the same destination. The [Markion project page](https://github.com/willmove/markion) is an optional online reference.

Add a link to the [reading notes](15-reading-notes.md). Change the project plan link label to “Next steps” and check that it still opens the plan.

## Check the exported result

| Use | Format | Check |
| :--- | :--- | :--- |
| Continue editing or track versions | Markdown | Source and local resources are present |
| Read in a browser | HTML | Styles, images, and links work |
| Preserve a page layout | PDF | Page breaks, wide tables, and fonts look right |
| Edit in an office suite | Word | Headings, tables, images, and equations are usable |
| Share a fixed visual copy | PNG or JPEG | Cropping, clarity, and completeness are correct |

Save your copy, choose a format from the export menu, and open the result to check it. Output can vary by export format and backend.

## Final checklist

- [ ] All placeholders have been replaced
- [ ] Local images are included
- [ ] Relative links point to existing files
- [ ] Code, tables, and equations fit in the output
- [ ] The editable Markdown source is saved

[plan]: 13-project-plan.md
