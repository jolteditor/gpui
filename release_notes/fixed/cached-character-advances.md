`TextSystem::advance` keeps the advances it has looked up. On Linux each call read
the font's tables again, which made measuring text character by character slow.
