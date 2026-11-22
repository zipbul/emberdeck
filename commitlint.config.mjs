export default {
  extends: ["@commitlint/config-conventional"],
  defaultIgnores: false,
  rules: {
    "body-empty": [2, "never"],
    "body-min-length": [2, "always", 20],
    "body-leading-blank": [2, "always"],
    "footer-leading-blank": [2, "always"],
    "ascii-only": [2, "always"],
    "no-attribution-trailer": [2, "always"],
  },
  plugins: [
    {
      rules: {
        "ascii-only": ({ raw }) => [
          !/[^\t\n\x20-\x7e]/.test(raw ?? ""),
          "write the message in English with printable ASCII characters only",
        ],
        "no-attribution-trailer": ({ raw }) => [
          !/^co-authored-by\s*:/im.test(raw ?? ""),
          "remove the Co-Authored-By trailer",
        ],
      },
    },
  ],
};
