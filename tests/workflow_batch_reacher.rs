use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use context_reducer_lab::workflow_batch::run_workflow;
use serde_json::Value;

struct TempTree(PathBuf);

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn workflow_batch_handles_reach_loop_and_sandboxed_capability_steps() -> anyhow::Result<()> {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir().join(format!(
        "context-reducer-workflow-batch-reacher-{}-{unique}",
        std::process::id()
    ));
    let _cleanup = TempTree(root.clone());
    fs::create_dir_all(root.join("cases"))?;

    let spec_path = root.join("cases/reacher.json");
    fs::write(
        &spec_path,
        r#"
{
  "name": "workflow-batch-reacher-test",
  "vars": {
    "counter": 0,
    "max": 3,
    "items": [
      { "name": "read", "kind": "io", "score": 1 },
      { "name": "edit", "kind": "io", "score": 3 },
      { "name": "assert", "kind": "guard", "score": 2 }
    ]
  },
  "steps": [
    {
      "id": "derive",
      "set": {
        "high_value": {
          "filter": {
            "items": { "ref": "vars.items" },
            "as": "item",
            "if": {
              "gte": [
                { "get": { "from": { "ref": "vars.item" }, "key": "score" } },
                2
              ]
            }
          }
        },
        "names": {
          "map": {
            "items": { "ref": "vars.items" },
            "as": "item",
            "expr": { "get": { "from": { "ref": "vars.item" }, "key": "name" } }
          }
        },
        "io_groups": {
          "group_by": {
            "items": { "ref": "vars.items" },
            "as": "item",
            "key": { "get": { "from": { "ref": "vars.item" }, "key": "kind" } }
          }
        }
      }
    },
    {
      "id": "write_seed",
      "write_file": {
        "path": "reports/tmp-workflow-batch-reacher-test/seed.txt",
        "content": "summary: read-only\n"
      }
    },
    {
      "id": "reach_loop",
      "while": {
        "lt": [
          { "ref": "vars.counter" },
          { "ref": "vars.max" }
        ]
      },
      "max_iterations": 5,
      "steps": [
        {
          "id": "write_checkpoint",
          "write_file": {
            "path": "reports/tmp-workflow-batch-reacher-test/checkpoint-${vars.counter}.txt",
            "content": "checkpoint=${vars.counter}\n"
          }
        },
        {
          "id": "increment",
          "set": {
            "counter": {
              "add": [
                { "ref": "vars.counter" },
                1
              ]
            }
          }
        }
      ]
    },
    {
      "id": "copy_seed",
      "copy_file": {
        "from": "reports/tmp-workflow-batch-reacher-test/seed.txt",
        "to": "reports/tmp-workflow-batch-reacher-test/edited.txt"
      }
    },
    {
      "id": "edit_seed",
      "edit_file": {
        "path": "reports/tmp-workflow-batch-reacher-test/edited.txt",
        "operations": [
          {
            "op": "replace",
            "pattern": "read-only",
            "content": "rich-capability",
            "count": 1
          },
          {
            "op": "insert_after",
            "pattern": "summary: rich-capability",
            "content": "looped=${vars.counter}\n",
            "count": 1
          }
        ]
      }
    },
    {
      "id": "read_edited",
      "read_file": {
        "path": "reports/tmp-workflow-batch-reacher-test/edited.txt",
        "var": "edited"
      }
    },
    {
      "id": "build_summary",
      "set": {
        "summary_object": {
          "from_entries": [
            [ "counter", { "ref": "vars.counter" } ],
            [ "names", { "ref": "vars.names" } ],
            [ "high_value_count", { "len": { "ref": "vars.high_value" } } ],
            [ "edited", { "ref": "vars.edited" } ]
          ]
        }
      }
    },
    {
      "id": "write_summary",
      "write_json": {
        "path": "reports/tmp-workflow-batch-reacher-test/summary.json",
        "value": {
          "ref": "vars.summary_object"
        }
      }
    },
    {
      "id": "read_summary",
      "read_json": {
        "path": "reports/tmp-workflow-batch-reacher-test/summary.json",
        "var": "summary"
      }
    },
    {
      "id": "assert_summary",
      "assert": {
        "and": [
          {
            "eq": [
              { "get": { "from": { "ref": "vars.summary" }, "key": "counter" } },
              3
            ]
          },
          {
            "eq": [
              { "get": { "from": { "ref": "vars.summary" }, "key": "high_value_count" } },
              2
            ]
          },
          {
            "contains": [
              { "get": { "from": { "ref": "vars.summary" }, "key": "edited" } },
              "rich-capability"
            ]
          }
        ]
      }
    }
  ]
}
"#,
    )?;

    let report_path = root.join("reports/reacher-report.json");
    let log_path = root.join("reports/reacher-log.jsonl");
    let summary = run_workflow(&spec_path, &report_path, &log_path)?;
    assert_eq!("ok", summary.status);

    let summary_json: Value = serde_json::from_str(&fs::read_to_string(
        root.join("reports/tmp-workflow-batch-reacher-test/summary.json"),
    )?)?;
    assert_eq!(summary_json["counter"], Value::from(3));
    assert_eq!(summary_json["high_value_count"], Value::from(2));
    assert!(summary_json["edited"]
        .as_str()
        .is_some_and(|text| text.contains("rich-capability")));

    Ok(())
}
