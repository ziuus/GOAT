import os

tests = """
    #[test]
    fn test_patch_atomicity_rollback() {
        use std::fs;
        use tempfile::tempdir;

        let dir = tempdir().unwrap();
        let file1 = dir.path().join("file1.txt");
        let file2 = dir.path().join("file2.txt");

        fs::write(&file1, "old 1").unwrap();
        fs::write(&file2, "old 2").unwrap();

        let mut patch = PatchProposal {
            patch_id: "patch-123".to_string(),
            mission_id: "m-1".to_string(),
            project_id: "p-1".to_string(),
            title: "Test Atomicity".to_string(),
            summary: "Test".to_string(),
            edits: vec![
                PatchEdit {
                    path: "file1.txt".to_string(),
                    original_content: "old 1".to_string(),
                    new_content: "new 1".to_string(),
                },
                PatchEdit {
                    path: "non_existent_dir/file2.txt".to_string(), // This will cause a write error since parent missing
                    original_content: "old 2".to_string(),
                    new_content: "new 2".to_string(),
                },
            ],
            diff_preview: "".to_string(),
            risk_level: "low".to_string(),
            estimated_impact: "".to_string(),
            checkpoint_required: false, // Testing manual fallback rollback
            suggested_validation: None,
            status: "proposed".to_string(),
            created_at: 0,
            applied_at: None,
            checkpoint_id: None,
        };

        let mgr = PatchManager::new();
        let res = mgr.apply_patch(&mut patch, dir.path(), None);
        
        assert!(res.is_err());
        let err_msg = res.unwrap_err().to_string();
        assert!(err_msg.contains("Fallback file-level rollback attempted"));

        // Verify rollback worked for file1
        let content1 = fs::read_to_string(&file1).unwrap();
        assert_eq!(content1, "old 1");
    }
"""

mgr_file = "src/patch_manager.rs"
with open(mgr_file, "r") as f:
    content = f.read()

if "fn test_patch_atomicity_rollback" not in content:
    content = content.replace("}", tests + "\n}")

with open(mgr_file, "w") as f:
    f.write(content)
