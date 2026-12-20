// Runs only for /assets/* (`run_worker_first` in wrangler.app.jsonc.example).
// `single-page-application` answers every miss with index.html and a 200,
// asset paths included, so a stale chunk URL boots as HTML (seen on a live
// workers.dev deploy, 2026-12-20). Asset files are never HTML: a miss or any
// HTML here becomes an uncached plain 404.
export default {
  async fetch(request, env) {
    const response = await env.ASSETS.fetch(request);
    const type = response.headers.get("content-type") || "";
    if (response.status === 404 || type.startsWith("text/html")) {
      return new Response("Not found\n", {
        status: 404,
        headers: {
          "content-type": "text/plain; charset=utf-8",
          "cache-control": "no-store",
          "x-content-type-options": "nosniff",
        },
      });
    }
    return response;
  },
};
