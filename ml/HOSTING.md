# Zero-cost hosting investigation — not deployed

Goal: online inference without users supplying provider keys, while keeping the owner on a verified ₹0 budget. This is a plan, not a live service or a promise of unlimited free access. No billing changes, new accounts, app integration or network uploads of user files have been made.

## Candidate

Cloudflare Workers Free is a possible home for small CPU-only inference: the published plan includes 100,000 requests/day and 10 ms CPU/request with a 128 MB isolate limit. Requests beyond the daily allowance fail. A deployment must be benchmarked, including cold starts and realistic payloads; these limits do not imply a model will fit. Workers Paid has a monthly minimum, so **do not enable it**. Confirm current terms, account setup, eligibility, all related product billing, and hard no-charge status before creating anything. Sources: [pricing](https://developers.cloudflare.com/workers/platform/pricing/) and [limits](https://developers.cloudflare.com/workers/platform/limits/).

The existing website's Vercel Hobby team has free resource allowances, but a shared project/team pause can affect the website; free allowances are not a substitute for abuse controls, account eligibility and checking whether the intended use complies with plan terms. Vercel's [Hobby documentation](https://vercel.com/docs/plans/hobby) says usage beyond limits can interrupt service. Avoid touching the live website for experiments.

## Preconditions for a future service

- First validate a model on independent-source, representative, consented data. The current classifiers are experiments only. Define supported file types/categories and fail closed for unknowns.
- Decide clearly whether filenames or extracted text leave the device. Obtain specific, revocable, informed consent **before** sending; users can always use the existing non-AI flow. Send only the smallest necessary excerpt, never whole folders or paths by default. Document host processing/logging, retention and deletion truthfully before enabling.
- No embedded owner provider key, no user-supplied AI key. Service-side restrictions, authentication/anonymous abuse resistance, bounded input size, request and user quotas, timeouts, error handling and provider free-plan hard stops are required. Anonymous clients cannot keep secrets: authentication, quotas and WAF must not be treated as perfect anti-abuse.
- Explicitly test logging and provider defaults: do not write filenames or content to application logs or analytics. Verify provider-level retention controls; don't promise zero retention without proof.
- A prediction is never permission to move or overwrite files. Keep the explicit Organize click, safe fallback and Undo; handle unavailable service without silently changing files.
- Run security, privacy and cross-platform end-to-end tests, verify deployment plan and cost controls, then obtain owner approval before activating the public endpoint.
