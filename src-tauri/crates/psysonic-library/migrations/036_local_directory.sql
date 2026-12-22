ALTER TABLE local_track_file ADD COLUMN directory TEXT NOT NULL DEFAULT '';

WITH RECURSIVE parts(server_id, track_id, directory, rest) AS (
    SELECT f.server_id,f.track_id,'',t.server_path FROM local_track_file f
      JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id
    UNION ALL
    SELECT server_id,track_id,
           CASE WHEN directory='' THEN substr(rest,1,instr(rest,'/')-1)
                ELSE directory || '/' || substr(rest,1,instr(rest,'/')-1) END,
           substr(rest,instr(rest,'/')+1)
      FROM parts WHERE instr(rest,'/')>0
)
UPDATE local_track_file AS f SET directory=p.directory
  FROM parts p WHERE p.server_id=f.server_id AND p.track_id=f.track_id AND instr(p.rest,'/')=0;

CREATE INDEX local_track_directory ON local_track_file (server_id, root_id, directory);

CREATE TABLE local_library_directory (
    server_id TEXT NOT NULL,
    root_id TEXT NOT NULL,
    path TEXT NOT NULL,
    parent TEXT NOT NULL,
    name TEXT NOT NULL,
    PRIMARY KEY (server_id, root_id, path),
    FOREIGN KEY (server_id, root_id) REFERENCES local_library_root (server_id,id) ON DELETE CASCADE
);
CREATE INDEX local_directory_children ON local_library_directory (server_id,root_id,parent);

WITH RECURSIVE ancestors(server_id,root_id,parent,rest) AS (
    SELECT DISTINCT server_id,root_id,'',directory FROM local_track_file WHERE directory!=''
    UNION
    SELECT server_id,root_id,
           CASE WHEN parent='' THEN substr(rest,1,instr(rest,'/')-1)
                ELSE parent || '/' || substr(rest,1,instr(rest,'/')-1) END,
           substr(rest,instr(rest,'/')+1)
      FROM ancestors WHERE instr(rest,'/')>0
), names AS (
    SELECT server_id,root_id,parent,
        CASE WHEN instr(rest,'/')>0 THEN substr(rest,1,instr(rest,'/')-1) ELSE rest END AS name
      FROM ancestors
)
INSERT OR IGNORE INTO local_library_directory (server_id,root_id,path,parent,name)
  SELECT server_id,root_id, CASE WHEN parent='' THEN name ELSE parent || '/' || name END,parent,name FROM names;
