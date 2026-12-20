Plan: remove lint expects file by file, run clippy, fix with no value change, keep those that would change values/API/unsafe layout with reason.
Go revive nolint stays: renaming UncertainError would change the public API.
