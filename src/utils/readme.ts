const GITHUB_ORIGIN = "https://github.com";
const RAW_ORIGIN = "https://raw.githubusercontent.com";

function resolveUrl(value: string, base: string, fallbackOrigin: string): string {
  const trimmed = value.trim();
  if (!trimmed) return "";
  if (trimmed.startsWith("#")) return trimmed;
  if (trimmed.startsWith("//")) return `https:${trimmed}`;

  if (/^[a-z][a-z0-9+.-]*:/i.test(trimmed)) {
    return /^(https?:|mailto:)/i.test(trimmed) ? trimmed : "";
  }

  if (trimmed.startsWith("/")) {
    return `${fallbackOrigin}${trimmed}`;
  }

  try {
    return new URL(trimmed, base).href;
  } catch {
    return "";
  }
}

export function prepareReadmeHtml(html: string, owner: string, name: string): string {
  const doc = new DOMParser().parseFromString(html, "text/html");

  doc.querySelectorAll("script, iframe, object, embed, form").forEach((node) => node.remove());

  const repoPath = `${encodeURIComponent(owner)}/${encodeURIComponent(name)}`;
  const linkBase = `${GITHUB_ORIGIN}/${repoPath}/blob/HEAD/`;
  const imageBase = `${RAW_ORIGIN}/${repoPath}/HEAD/`;

  doc.querySelectorAll("a[href]").forEach((anchor) => {
    const resolved = resolveUrl(anchor.getAttribute("href") ?? "", linkBase, GITHUB_ORIGIN);
    if (resolved) {
      anchor.setAttribute("href", resolved);
      anchor.setAttribute("target", "_blank");
      anchor.setAttribute("rel", "noopener noreferrer");
    } else {
      anchor.removeAttribute("href");
    }
  });

  doc.querySelectorAll("img[src]").forEach((image) => {
    const resolved = resolveUrl(image.getAttribute("src") ?? "", imageBase, GITHUB_ORIGIN);
    if (resolved) {
      image.setAttribute("src", resolved);
    } else {
      image.removeAttribute("src");
    }
  });

  doc.body.querySelectorAll("*").forEach((element) => {
    for (const attribute of Array.from(element.attributes)) {
      if (attribute.name.toLowerCase().startsWith("on")) {
        element.removeAttribute(attribute.name);
      }
    }
  });

  return doc.body.innerHTML;
}
