# Compare the workbooks of two folders in Excel: every value and formula, a sample of formats, and what hangs on the sheets.
# pwsh tests/excel.ps1 OLD_FOLDER NEW_FOLDER [LOG]
param([Parameter(Mandatory)][string]$OldDir, [Parameter(Mandatory)][string]$NewDir, [string]$Log = 'excel.txt')
$x=New-Object -ComObject Excel.Application; $x.Visible=$false; $x.DisplayAlerts=$false; $x.AutomationSecurity=3; $x.ScreenUpdating=$false; $x.EnableEvents=$false; $x.AskToUpdateLinks=$false
Add-Type -TypeDefinition @"
using System; using System.Security.Cryptography; using System.Text;
public static class Cells { public static string Folder=""; public static string Hash(object v){ using var h=IncrementalHash.CreateHash(HashAlgorithmName.SHA256); var b=new StringBuilder(); Action flush=()=>{ h.AppendData(Encoding.UTF8.GetBytes(b.ToString())); b.Clear(); };
 Action<object> add=c=>{ if(c is double d) b.Append(BitConverter.DoubleToInt64Bits(d)); else if(c!=null) b.Append(c.GetType().Name).Append((Folder=="" ? ""+Convert.ToString(c,System.Globalization.CultureInfo.InvariantCulture) : Convert.ToString(c,System.Globalization.CultureInfo.InvariantCulture).Replace(Folder,""))); b.Append('|'); if(b.Length>1000000) flush(); };
 if(v is Array a) foreach(var c in a) add(c); else add(v); flush(); return Convert.ToHexString(h.GetHashAndReset()).Substring(0,16); } }
"@
function Hash($v){ [Cells]::Hash($v) }
function Look($path){ $t=[Diagnostics.Stopwatch]::StartNew(); # links to neighbour files show the folder, which differs between the two
  [Cells]::Folder=[string](Split-Path $path); $w=$x.Workbooks.Open($path,0,$true); $ms=$t.ElapsedMilliseconds; $o=[ordered]@{ caption=($x.Caption -replace [regex]::Escape($w.Name),''); sheets=$w.Sheets.Count; names=Hash @($w.Names | ForEach-Object { $_.Name+$_.RefersTo }); styles=$w.Styles.Count }
 foreach($s in $w.Worksheets){ $u=$s.UsedRange; $k=$s.Name; $o["$k used"]=$u.Address(); $o["$k values"]=Hash $u.Value2; $o["$k formulas"]=Hash $u.Formula2; $o["$k visible"]=$s.Visible
  $g=[Random]::new(7); $nr=$u.Rows.Count; $nc=$u.Columns.Count; $f=for($i=0;$i -lt 60;$i++){ $r=if($i -lt 20){ 1+$i%$nr } else { 1+$g.Next($nr) }; $q=$u.Cells.Item($r,1+$g.Next($nc)); "$($q.Address()) $($q.NumberFormat)/$($q.Interior.Color)/$($q.Font.Bold)/$($q.Font.Size)/$($q.MergeCells)/$($q.HorizontalAlignment)/$($q.Text)/$($q.RowHeight)/$($q.ColumnWidth)/$($q.EntireRow.Hidden)" }; $o["$k looks"]=Hash $f
  $o["$k things"]="comments $($s.Comments.Count) links $($s.Hyperlinks.Count) charts $($s.ChartObjects().Count) tables $($s.ListObjects.Count) rules $($s.Cells.FormatConditions.Count) shapes $($s.Shapes.Count) pivots $($s.PivotTables().Count) filter $($s.AutoFilterMode)" }
 $w.Close($false); $o["ms"]=$ms; $o }
try { foreach($f in Get-ChildItem $NewDir -Filter *.xlsx){ $old=Join-Path $OldDir $f.Name; if(!(Test-Path $old)){ continue }
  $line=try { $a=Look (Resolve-Path $old).Path; try { $b=Look $f.FullName; $bad=@($a.Keys | Where-Object { $_ -ne 'ms' -and "$($a[$_])" -ne "$($b[$_])" }); if($bad){ "DIFFERENT "+(($bad | Select-Object -First 6 | ForEach-Object { "$_ [$($a[$_])] [$($b[$_])]" }) -join '; ') } else { "same, $($a.Count-1) checks, opens in $($a.ms) -> $($b.ms) ms" } } catch { "NEW DOES NOT OPEN $($_.Exception.Message)" } } catch { "old does not open $($_.Exception.Message)" }
  "$($f.Name) $line" | Tee-Object -FilePath $Log -Append } } finally { $x.Quit(); [void][Runtime.InteropServices.Marshal]::ReleaseComObject($x) }

