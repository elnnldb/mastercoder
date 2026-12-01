// Lab 10-01 — Fluent builder
//
// **WHY:** Builders assemble complex values with defaults and validation at `build()`. Prefer for many optional fields over telescoping ctors.
//
// **WORKED EXAMPLE:** `HttpRequest::Builder` sets method/url; build fails without url.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <optional>
#include <stdexcept>
#include <string>

struct HttpRequest {
  std::string method;
  std::string url;
  int timeout_ms;

  class Builder {
   public:
    Builder& method(std::string m) {
      method_ = std::move(m);
      return *this;
    }
    Builder& url(std::string u) {
      url_ = std::move(u);
      return *this;
    }
    Builder& timeout_ms(int t) {
      timeout_ = t;
      return *this;
    }
    HttpRequest build() const {
      if (!url_) {
        throw std::runtime_error("url required");
      }
      return HttpRequest{method_.value_or("GET"), *url_, timeout_.value_or(5000)};
    }

   private:
    std::optional<std::string> method_;
    std::optional<std::string> url_;
    std::optional<int> timeout_;
  };
};

MC_TEST(builder_defaults) {
  auto req = HttpRequest::Builder().url("https://x").build();
  MC_REQUIRE_EQ(req.method, std::string("GET"));
  MC_REQUIRE_EQ(req.timeout_ms, 5000);
}

MC_TEST(builder_custom) {
  auto req = HttpRequest::Builder().method("POST").url("/v1").timeout_ms(100).build();
  MC_REQUIRE_EQ(req.method, std::string("POST"));
  MC_REQUIRE_EQ(req.url, std::string("/v1"));
  MC_REQUIRE_EQ(req.timeout_ms, 100);
}

MC_TEST(builder_requires_url) {
  bool threw = false;
  try {
    (void)HttpRequest::Builder().method("GET").build();
  } catch (const std::runtime_error&) {
    threw = true;
  }
  MC_REQUIRE(threw);
}

MC_RUN_ALL()
