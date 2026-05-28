;;  Headings
;; -------------------------------------------------
(heading_marker) @keyword
;; -------------------------------------------------
;;  Bold & Italic
;; -------------------------------------------------
(bold_asterisk) @strong
(bold_underscore) @strong
(italic_asterisk) @emphasis
(italic_underscore) @emphasis
;; -------------------------------------------------
;;  Links
;; -------------------------------------------------
(link) @string
(link_reference) @string
;; -------------------------------------------------
;;  Tags & Emojis
;; -------------------------------------------------
(tag_paren) @constant
(tag_simple) @constant
(emoji) @constant
;; -------------------------------------------------
;;  Arguments & Statements (blue + bold)
;; -------------------------------------------------
(argument_definition) @type
(argument_reference) @type
(argument_mention) @type
(statement_definition) @type
(statement_reference) @type
(statement_mention) @type
;; -------------------------------------------------
;;  Data blocks & Front‑matter
;; -------------------------------------------------
(data_open) @comment
(data_close) @comment
(data_content) @comment
(frontmatter_marker) @comment
(frontmatter_content) @comment
;; -------------------------------------------------
;;  Comments
;; -------------------------------------------------
(comment_line) @comment
(comment_block) @comment
(comment_html) @comment
;; -------------------------------------------------
;;  Inference blocks
;; -------------------------------------------------
(inference_marker) @keyword
(inference_rule) @string
;; -------------------------------------------------
;;  List items
;; -------------------------------------------------
(list_marker) @keyword
;; -------------------------------------------------
;;  Punctuation
;; -------------------------------------------------
(punctuation) @punctuation
