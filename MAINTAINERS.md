# Maintainers

## Core Team

### Project Lead
- **Names**: RenewIO Core Team
- **Email**: core@renewio.dev
- **GitHub**: @renewio-core
- **Responsibilities**: Project vision, architecture decisions, releases

### Backend Lead
- **Name**: Backend Architecture Owner
- **Email**: backend@renewio.dev
- **GitHub**: @backend-lead
- **Responsibilities**: Backend architecture, database design, performance

### Security Lead
- **Name**: Security Maintainer
- **Email**: security@renewio.dev
- **GitHub**: @security-lead
- **Responsibilities**: Security vulnerabilities, dependency audits, compliance

## Maintainers

Maintainers have merge permissions and can approve pull requests:

| Name | GitHub | Area | Timezone |
|------|--------|------|----------|
| Core Team | @renewio-core | All | UTC |
| Backend Lead | @backend-lead | Backend/API | UTC |
| Security Lead | @security-lead | Security | UTC |

## Contributing Process

1. Fork the repository
2. Create a feature branch
3. Make your changes following [CONTRIBUTING.md](CONTRIBUTING.md)
4. Submit a pull request
5. Wait for review from at least one maintainer
6. Address feedback
7. Merge after approval

## Maintenance Activities

### Regular Tasks
- **Daily**: Review new issues and discussions
- **Weekly**: Triage pull requests, security updates
- **Monthly**: Dependency updates, release planning
- **Quarterly**: Architecture review, roadmap update

### Release Process
1. Prepare release notes
2. Bump version in Cargo.toml
3. Update CHANGELOG.md
4. Create GitHub release
5. Publish to crates.io (if applicable)
6. Announce on social channels

## Decision Making

### Small Changes (< 100 lines)
- Single maintainer approval required

### Medium Changes (100-500 lines)
- Two maintainer reviews required

### Large Changes (> 500 lines)
- All core team members notified
- 72-hour review period
- Discussion resolution required

### Breaking Changes
- Full team consensus required
- 1-week discussion period
- Deprecation period (if applicable)

## Code Review Guidelines

- All code must follow style guide
- Tests required for all changes
- Documentation updated for public APIs
- Security review for sensitive areas
- Performance impact considered

## Release Schedule

- **Minor releases**: Monthly (new features, non-breaking)
- **Patch releases**: As needed (bug fixes)
- **Major releases**: Annually (breaking changes)

## Contact

### For Questions
- **General**: discussions@renewio.dev
- **Security**: security@renewio.dev
- **Issues**: GitHub Issues

### Office Hours
- Maintainers available in Discord/Slack for live discussion
- See [README.md](README.md#community--support) for links

---

**Last Updated**: May 11, 2026
