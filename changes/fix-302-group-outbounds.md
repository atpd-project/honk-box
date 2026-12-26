Fixed

- A reload that adds members to a group, reorders them, or removes a member that was also deleted from the configuration no longer closes the connections of all groups. This now also holds for groups that list their members in `outbounds`, and for new subgroups. (#302)
