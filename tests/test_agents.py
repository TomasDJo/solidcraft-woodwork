"""The agent instructions: every skill in .agents/skills has a SKILL.md named after its folder
with a description, and AGENTS.md's router lists each one."""
from helpers import ROOT


def test_agent_skills_are_routed(approval):
    router = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
    folders = sorted(p for p in (ROOT / ".agents" / "skills").iterdir() if p.is_dir())
    assert folders
    for folder in folders:
        skill = folder / "SKILL.md"
        assert skill.is_file(), f"{folder.name} has no SKILL.md"
        head = skill.read_text(encoding="utf-8").split("---")[1]
        assert f"name: {folder.name}\n" in head, f"{folder.name}: name does not match the folder"
        assert "\ndescription: " in head, f"{folder.name} has no description"
        assert f"`.agents/skills/{folder.name}/SKILL.md`" in router, f"AGENTS.md does not route {folder.name}"
