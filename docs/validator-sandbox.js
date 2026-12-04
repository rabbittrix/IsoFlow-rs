/**
 * Client-side validator mirroring isoflow-core heuristics (vanilla JS, no network).
 */

const SAMPLES = {
  pacs008: {
    label: "Valid pacs.008 (MX)",
    file: "pacs008.xml",
    body: `<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08">
  <FIToFICstmrCdtTrf>
    <GrpHdr>
      <MsgId>ISOFlow-EXAMPLE-001</MsgId>
      <CreDtTm>2026-01-15T12:00:00Z</CreDtTm>
      <NbOfTxs>1</NbOfTxs>
    </GrpHdr>
  </FIToFICstmrCdtTrf>
</Document>`,
  },
  mt103: {
    label: "Valid SWIFT MT103",
    file: "mt103.txt",
    body: `{1:F01BANKAAAAAXXXX0000000000}
{2:I103BANKBBBBXXXXN}
{4:
:20:REF-ISOFlow-103
:23B:CRED
:32A:260115EUR1000,00
:50K:/12345678
Ordering Customer
:59:/87654321
Beneficiary Name
-}`,
  },
  invalid: {
    label: "Invalid / malformed",
    file: "invalid.txt",
    body: `{1:F01BANKGB2LXXXX0000000000}
{2:I103BANKBBBBXXXXN}
:20:BROKEN-REF-001
:32A:260115EUR50,00`,
  },
};

function looksLikeXml(payload) {
  return payload.startsWith("<") || payload.startsWith("<?xml");
}

function looksLikeMt(payload) {
  return payload.startsWith("{") || payload.includes("{1:");
}

function looksLikeMx(payload) {
  const markers = [
    "urn:iso:std:iso:20022",
    ":Document>",
    "<AppHdr",
    "<Document",
    "BizMsgEnvlp",
  ];
  return markers.some((m) => payload.includes(m));
}

function detectFormat(payload) {
  const trimmed = payload.trim();
  if (!trimmed) {
    return { ok: false, error: "Unsupported message format: message payload is empty" };
  }

  if (looksLikeMt(trimmed)) {
    return { ok: true, kind: "MtMessage", messageType: "SWIFT MT" };
  }

  if (looksLikeXml(trimmed)) {
    if (looksLikeMx(trimmed)) {
      return { ok: true, kind: "MxMessage", messageType: "ISO 20022 MX" };
    }
    return { ok: true, kind: "Iso20022", messageType: "ISO 20022" };
  }

  return {
    ok: false,
    error: "Unsupported message format: unable to classify payload as MT, MX, or ISO 20022 XML",
  };
}

function validateXmlWellFormed(xml) {
  const parser = new DOMParser();
  const doc = parser.parseFromString(xml, "application/xml");
  const err = doc.querySelector("parsererror");
  if (err) {
    const text = err.textContent.replace(/\s+/g, " ").trim();
    return { ok: false, error: `XML parsing error: ${text}` };
  }

  const walker = doc.createTreeWalker(doc, NodeFilter.SHOW_ELEMENT);
  let depth = 0;
  let node = walker.currentNode;
  while (node) {
    if (node !== doc && node.childElementCount > 0) {
      depth += 1;
    }
    node = walker.nextNode();
  }

  if (!doc.documentElement) {
    return { ok: false, error: "XML parsing error: no root element" };
  }

  return { ok: true, depth };
}

function validateMtBlocks(mt) {
  const block1 = mt.indexOf("{1:");
  const block4 = mt.indexOf("{4:");
  if (block1 === -1) {
    return {
      ok: false,
      error: "Invalid SWIFT MT structure: missing mandatory blocks {1} or {4}",
    };
  }
  if (block4 === -1) {
    return {
      ok: false,
      error: "Invalid SWIFT MT structure: missing mandatory blocks {1} or {4}",
    };
  }
  if (block1 >= block4) {
    return {
      ok: false,
      error: "Validation failed: SWIFT MT block `{4:` must appear after block `{1:`",
    };
  }
  return { ok: true };
}

function formatDetected(kind, messageType) {
  return `${kind} { message_type: "${messageType}" }`;
}

function validatePayload(payload, filePath) {
  const detected = detectFormat(payload);
  if (!detected.ok) {
    return { ok: false, filePath, error: detected.error };
  }

  if (detected.kind === "Iso20022" || detected.kind === "MxMessage") {
    const xmlCheck = validateXmlWellFormed(payload);
    if (!xmlCheck.ok) {
      return { ok: false, filePath, error: xmlCheck.error };
    }
  } else {
    const mtCheck = validateMtBlocks(payload);
    if (!mtCheck.ok) {
      return { ok: false, filePath, error: mtCheck.error };
    }
  }

  return {
    ok: true,
    filePath,
    kind: detected.kind,
    messageType: detected.messageType,
  };
}

function renderResult(el, result) {
  if (result.ok) {
    el.className = "terminal-out success";
    el.innerHTML = `<span class="headline">✓ Validation Successful</span>
  Format detected: <span class="detail-ok">${formatDetected(result.kind, result.messageType)}</span>
  File path: ${result.filePath}
  Status: Well-formed and structurally valid`;
    return;
  }

  el.className = "terminal-out error";
  el.innerHTML = `<span class="headline">✗ Validation Failed</span>
  Error details: <span class="detail-bad">${result.error}</span>
  File path: ${result.filePath}`;
}

export function initPlayground() {
  const editor = document.getElementById("message-editor");
  const output = document.getElementById("validation-output");
  const tabs = document.querySelectorAll("[data-sample]");
  const runBtn = document.getElementById("run-validation");
  if (!editor || !output || !runBtn) return;

  let activeFile = SAMPLES.pacs008.file;

  function loadSample(key) {
    const sample = SAMPLES[key];
    if (!sample) return;
    activeFile = sample.file;
    editor.value = sample.body;
    tabs.forEach((tab) => {
      tab.classList.toggle("active", tab.dataset.sample === key);
    });
    output.className = "terminal-out";
    output.textContent = "Ready — click Run Local Validation (no network requests).";
  }

  tabs.forEach((tab) => {
    tab.addEventListener("click", () => loadSample(tab.dataset.sample));
  });

  runBtn.addEventListener("click", () => {
    const result = validatePayload(editor.value, activeFile);
    renderResult(output, result);
  });

  loadSample("pacs008");
}